use crate::auth::service::hash_password;
use crate::entity::{article, category, navigation_menu, product, role, staff, ProductAvailability, StaffRole};
use crate::navigation::service::{HEADER_KEY, HEADER_SEED};
use crate::state::AppState;
use chrono::{NaiveDate, Utc};
use sea_orm::{ActiveModelTrait, EntityTrait, PaginatorTrait, Set, TransactionTrait};
use tracing::info;
use uuid::Uuid;

pub async fn run(state: &AppState) -> Result<(), crate::error::AppError> {
    let role_count = role::Entity::find().count(&state.db).await?;
    if role_count == 0 {
        seed_admin(state).await?;
        info!("seeded admin role + staff");
    }
    let category_count = category::Entity::find().count(&state.db).await?;
    let article_count = article::Entity::find().count(&state.db).await?;
    // Staff can delete every category; reseeding then would hit the unique
    // article slugs and stop the server from starting.
    if category_count == 0 && article_count == 0 {
        seed_catalog(state).await?;
        info!("seeded catalog + articles");
    }
    let menu_count = navigation_menu::Entity::find().count(&state.db).await?;
    if menu_count == 0 {
        seed_header_nav(state).await?;
        info!("seeded header navigation");
    }
    Ok(())
}

async fn seed_header_nav(state: &AppState) -> Result<(), crate::error::AppError> {
    let now = Utc::now().fixed_offset();
    navigation_menu::ActiveModel {
        id: Set(Uuid::new_v4()),
        key: Set(HEADER_KEY.into()),
        content: Set(serde_json::from_str(HEADER_SEED).map_err(anyhow::Error::from)?),
        version: Set(1),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&state.db)
    .await?;
    Ok(())
}

async fn seed_admin(state: &AppState) -> Result<(), crate::error::AppError> {
    let now = Utc::now().fixed_offset();
    let role_id = Uuid::new_v4();
    let txn = state.db.begin().await?;
    role::ActiveModel {
        id: Set(role_id),
        name: Set("Quản trị viên".into()),
        description: Set(Some("Vai trò hệ thống".into())),
        r#type: Set(StaffRole::Admin),
        is_system: Set(true),
        dashboard_widgets: Set(serde_json::json!([])),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;

    staff::ActiveModel {
        id: Set(Uuid::new_v4()),
        email: Set(state.config.admin_email.to_lowercase()),
        password_hash: Set(hash_password(&state.config.admin_password)?),
        full_name: Set("Admin".into()),
        role_id: Set(role_id),
        is_active: Set(true),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;
    txn.commit().await?;
    Ok(())
}

async fn seed_catalog(state: &AppState) -> Result<(), crate::error::AppError> {
    let now = Utc::now().fixed_offset();
    let health_id = Uuid::new_v4();
    let home_id = Uuid::new_v4();
    let txn = state.db.begin().await?;

    category::ActiveModel {
        id: Set(health_id),
        slug: Set("cham-soc-suc-khoe".into()),
        name: Set("Chăm sóc sức khỏe".into()),
        description: Set(
            "Thực phẩm bảo vệ sức khỏe và sản phẩm hỗ trợ giấc ngủ, làm việc, phục hồi hàng ngày."
                .into(),
        ),
        image_url: Set(None),
        image_alt: Set(None),
        home_position: Set(None),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;

    category::ActiveModel {
        id: Set(home_id),
        slug: Set("thiet-bi-gia-dung".into()),
        name: Set("Thiết bị gia dụng".into()),
        description: Set(
            "Thiết bị nhỏ dùng tại nhà, thông số kỹ thuật rõ, bảo hành minh bạch.".into(),
        ),
        image_url: Set(None),
        image_alt: Set(None),
        home_position: Set(None),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&txn)
    .await?;

    insert_product(
        &txn,
        now,
        health_id,
        "tra-thao-moc-ngu-ngon",
        "Trà thảo mộc ngủ ngon",
        "Hỗn hợp cỏ ngọt, hoa cúc và tâm sen, pha túi lọc, dùng buổi tối.",
        "Trà thảo mộc ngủ ngon là sản phẩm pha sẵn dạng túi lọc. Mỗi túi 2g gồm cỏ ngọt, hoa cúc và tâm sen. Dùng 1 túi với 200ml nước 80–90°C, ủ 5 phút, uống trước khi ngủ 30–60 phút. Không phải thuốc, không thay thế điều trị y khoa.",
        189_000,
        Some(220_000),
        "VCB-TRA-001",
        serde_json::json!([
            {"label":"Khối lượng","value":"20 túi × 2g"},
            {"label":"Thành phần","value":"Cỏ ngọt, hoa cúc, tâm sen"},
            {"label":"Cách pha","value":"200ml nước 80–90°C, ủ 5 phút"},
            {"label":"Xuất xứ","value":"Việt Nam"}
        ]),
        serde_json::json!([
            "Thành phần ghi rõ trên bao bì, không hương liệu tổng hợp.",
            "Túi lọc đơn, tiện dùng mỗi tối.",
            "Phù hợp người muốn thay nước lọc buổi tối bằng trà thảo mộc."
        ]),
        serde_json::json!([
            "Đặt 1 túi vào tách, đổ 200ml nước 80–90°C.",
            "Ủ 5 phút, bỏ túi, uống ấm.",
            "Không dùng cho trẻ em dưới 12 tuổi, phụ nữ mang thai khi chưa hỏi bác sĩ."
        ]),
        serde_json::json!([
            {"question":"Trà này có caffeine không?","answer":"Không. Hỗn hợp cỏ ngọt, hoa cúc và tâm sen không chứa caffeine."},
            {"question":"Uống bao nhiêu túi mỗi ngày?","answer":"1 túi vào buổi tối. Không dùng quá 2 túi/ngày."}
        ]),
    )
    .await?;

    insert_product(
        &txn,
        now,
        health_id,
        "vien-uong-collagen-30-vien",
        "Viên uống collagen 30 viên",
        "Collagen peptide 1000mg/viên, hộp 30 viên, uống sau bữa sáng.",
        "Viên uống collagen peptide 1000mg mỗi viên, hộp 30 viên. Uống 1 viên sau bữa sáng với nước lọc. Đây là thực phẩm bảo vệ sức khỏe, không phải thuốc, không có tác dụng chữa bệnh.",
        459_000,
        None,
        "VCB-COL-030",
        serde_json::json!([
            {"label":"Hàm lượng","value":"1000mg collagen peptide / viên"},
            {"label":"Quy cách","value":"Hộp 30 viên"},
            {"label":"Hướng dẫn","value":"1 viên/ngày sau bữa sáng"},
            {"label":"Bảo quản","value":"Nơi khô, dưới 30°C"}
        ]),
        serde_json::json!([
            "Hàm lượng collagen ghi trên nhãn, kiểm tra được khi đối chiếu hộp.",
            "Một viên mỗi ngày, dễ duy trì."
        ]),
        serde_json::json!([
            "Uống 1 viên sau bữa sáng với nước lọc.",
            "Không dùng cho người dị ứng thành phần trên nhãn."
        ]),
        serde_json::json!([
            {"question":"Dùng được cho người ăn chay?","answer":"Không. Collagen peptide nguồn gốc động vật. Người ăn chay cần sản phẩm khác."},
            {"question":"Khi nào thấy hiệu quả?","answer":"Thực phẩm bảo vệ sức khỏe không cam kết thời điểm. Dùng đủ 30 ngày theo hướng dẫn trên hộp."}
        ]),
    )
    .await?;

    insert_product(
        &txn,
        now,
        home_id,
        "may-massage-co-vai-gay",
        "Máy massage cổ vai gáy",
        "Gối massage 6 đầu, nhiệt 42°C, dùng điện 5V, bảo hành 12 tháng.",
        "Máy massage cổ vai gáy dạng gối, 6 đầu massage, có chế độ nhiệt khoảng 42°C. Nguồn USB 5V. Dùng khi ngồi làm việc 10–15 phút/lần. Không dùng khi đang viêm da vùng cổ, không dùng khi lái xe.",
        790_000,
        None,
        "VCB-MSG-006",
        serde_json::json!([
            {"label":"Đầu massage","value":"6 đầu"},
            {"label":"Nhiệt","value":"Khoảng 42°C"},
            {"label":"Nguồn","value":"USB 5V"},
            {"label":"Bảo hành","value":"12 tháng"}
        ]),
        serde_json::json!([
            "Dùng tại chỗ làm việc, không cần ổ cắm riêng nếu có USB.",
            "Bảo hành 12 tháng theo hóa đơn."
        ]),
        serde_json::json!([
            "Đeo quanh cổ, cắm USB, chọn mức rung.",
            "Mỗi lần 10–15 phút, nghỉ giữa các lần.",
            "Tắt nhiệt nếu da nhạy cảm."
        ]),
        serde_json::json!([
            {"question":"Dùng được khi đang đau cổ cấp?","answer":"Không tự ý dùng khi đau cấp, chấn thương hoặc sau phẫu thuật. Hỏi bác sĩ trước."},
            {"question":"Bảo hành như thế nào?","answer":"12 tháng lỗi kỹ thuật, đổi tại điểm bán khi còn hóa đơn. Không bảo hành va đập, vào nước."}
        ]),
    )
    .await?;

    insert_article(
        &txn,
        now,
        "cach-doc-nhan-thuc-pham-bao-ve-suc-khoe",
        "Cách đọc nhãn thực phẩm bảo vệ sức khỏe",
        "Đối chiếu tên thành phần, hàm lượng mỗi viên, đối tượng dùng và cảnh báo trên nhãn trước khi mua.",
        NaiveDate::from_ymd_opt(2026, 12, 1).expect("valid date"),
        serde_json::json!([
            {"heading":"Ba dòng bắt buộc trên nhãn","body":"Tên thành phần (ví dụ collagen peptide), hàm lượng mỗi viên hoặc mỗi lần dùng, và đối tượng không dùng. Thiếu một trong ba dòng thì không đủ thông tin để so sánh sản phẩm."},
            {"heading":"Thực phẩm bảo vệ sức khỏe không phải thuốc","body":"Nhãn hợp lệ ghi rõ không có tác dụng chữa bệnh. Nếu quảng cáo chữa bệnh, đó không phải mô tả đúng loại hàng này."},
            {"heading":"Khi nào hỏi bác sĩ","body":"Đang mang thai, cho con bú, đang dùng thuốc kê đơn, hoặc có bệnh mạn tính — hỏi bác sĩ trước khi dùng, kể cả sản phẩm không kê đơn."}
        ]),
    )
    .await?;

    insert_article(
        &txn,
        now,
        "mua-thiet-bi-gia-dung-can-xem-gi",
        "Mua thiết bị gia dụng nhỏ: cần xem nguồn điện và bảo hành",
        "Kiểm tra điện áp, thời gian dùng mỗi lần, điều kiện bảo hành và hóa đơn trước khi đặt mua.",
        NaiveDate::from_ymd_opt(2026, 12, 10).expect("valid date"),
        serde_json::json!([
            {"heading":"Nguồn điện","body":"Ghi rõ 5V USB hay 220V. Thiết bị USB dùng được trên laptop; thiết bị 220V cần ổ cắm và không dùng ngoài trời ướt."},
            {"heading":"Bảo hành","body":"Thời hạn (ví dụ 12 tháng), lỗi được đổi, và trường hợp từ chối (va đập, vào nước). Giữ hóa đơn điện tử."}
        ]),
    )
    .await?;

    txn.commit().await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn insert_product(
    txn: &sea_orm::DatabaseTransaction,
    now: chrono::DateTime<chrono::FixedOffset>,
    category_id: Uuid,
    slug: &str,
    name: &str,
    short_description: &str,
    description: &str,
    price: i64,
    compare_at_price: Option<i64>,
    sku: &str,
    specs: serde_json::Value,
    benefits: serde_json::Value,
    usage: serde_json::Value,
    faqs: serde_json::Value,
) -> Result<(), crate::error::AppError> {
    product::ActiveModel {
        id: Set(Uuid::new_v4()),
        slug: Set(slug.into()),
        name: Set(name.into()),
        short_description: Set(short_description.into()),
        description: Set(description.into()),
        price: Set(price),
        compare_at_price: Set(compare_at_price),
        currency: Set("VND".into()),
        sku: Set(sku.into()),
        brand: Set("VCBECOM".into()),
        availability: Set(ProductAvailability::InStock),
        category_id: Set(category_id),
        images: Set(serde_json::json!([])),
        specs: Set(specs),
        benefits: Set(benefits),
        usage: Set(usage),
        faqs: Set(faqs),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(txn)
    .await?;
    Ok(())
}

async fn insert_article(
    txn: &sea_orm::DatabaseTransaction,
    now: chrono::DateTime<chrono::FixedOffset>,
    slug: &str,
    title: &str,
    description: &str,
    date: NaiveDate,
    sections: serde_json::Value,
) -> Result<(), crate::error::AppError> {
    article::ActiveModel {
        id: Set(Uuid::new_v4()),
        slug: Set(slug.into()),
        title: Set(title.into()),
        description: Set(description.into()),
        author: Set("VCBECOM".into()),
        date_published: Set(date),
        date_modified: Set(date),
        sections: Set(sections),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(txn)
    .await?;
    Ok(())
}

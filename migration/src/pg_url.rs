/**
 * Function để tách URL của database thành URL và schema
 */
pub fn split_database_url(raw: &str) -> (String, Option<String>) {
    let Some((base, query)) = raw.split_once('?') else {
        return (raw.to_string(), None);
    };
    let mut schema = None;
    let mut kept = Vec::new();
    for pair in query.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        if k == "schema" {
            let v = v.trim();
            if !v.is_empty() {
                schema = Some(v.to_string());
            }
        } else {
            kept.push(pair);
        }
    }
    let url = if kept.is_empty() {
        base.to_string()
    } else {
        format!("{base}?{}", kept.join("&"))
    };
    (url, schema)
}

/**
 * Function để xác định schema của database
 */
pub fn resolve_schema(env_schema: Option<&str>, url_schema: Option<&str>) -> String {
    env_schema
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| url_schema.map(str::trim).filter(|s| !s.is_empty()))
        .unwrap_or("public")
        .to_string()
}

/**
 * Function để quote ident của database
 */
pub fn quote_ident(name: &str) -> Result<String, String> {
    if !is_safe_ident(name) {
        return Err(format!(
            "invalid Postgres schema name `{name}` (use letters, digits, `_`, `-`)"
        ));
    }
    Ok(format!("\"{name}\""))
}

/**
 * Function để tạo schema sql của database
 */
pub fn create_schema_sql(schema: &str) -> Result<Option<String>, String> {
    if schema == "public" {
        return Ok(None);
    }
    Ok(Some(format!(
        "CREATE SCHEMA IF NOT EXISTS {}",
        quote_ident(schema)?
    )))
}

/**
 * Function để kiểm tra xem ident có an toàn không
 */
fn is_safe_ident(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if name.len() > 63 {
        return false;
    }
    (first.is_ascii_alphabetic() || first == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_prisma_schema_keeps_ssl() {
        let raw = "postgresql://u:p@host:5432/postgres?sslmode=require&schema=vcb-ecommerce";
        let (url, schema) = split_database_url(raw);
        assert_eq!(schema.as_deref(), Some("vcb-ecommerce"));
        assert_eq!(url, "postgresql://u:p@host:5432/postgres?sslmode=require");
    }

    #[test]
    fn schema_only_query() {
        let raw = "postgresql://u:p@localhost:5432/cqa_crm?schema=vcb-ecommerce";
        let (url, schema) = split_database_url(raw);
        assert_eq!(schema.as_deref(), Some("vcb-ecommerce"));
        assert_eq!(url, "postgresql://u:p@localhost:5432/cqa_crm");
    }

    #[test]
    fn env_wins_over_url() {
        assert_eq!(
            resolve_schema(Some("shop"), Some("vcb-ecommerce")),
            "shop"
        );
        assert_eq!(
            resolve_schema(None, Some("vcb-ecommerce")),
            "vcb-ecommerce"
        );
        assert_eq!(resolve_schema(Some("  "), None), "public");
    }

    #[test]
    fn create_sql_quotes_hyphen() {
        assert_eq!(
            create_schema_sql("vcb-ecommerce").unwrap().as_deref(),
            Some("CREATE SCHEMA IF NOT EXISTS \"vcb-ecommerce\"")
        );
        assert_eq!(create_schema_sql("public").unwrap(), None);
        assert!(create_schema_sql("drop;--").is_err());
    }
}

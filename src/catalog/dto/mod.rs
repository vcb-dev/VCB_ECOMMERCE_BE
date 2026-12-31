/**
 * File này dùng để định nghĩa các DTO cho catalog
 */

mod create_category;
mod create_product;
mod product_query;
mod save_product;
mod update_category;

pub use create_category::CreateCategoryDto;
pub use create_product::CreateProductDto;
pub use product_query::ProductQuery;
pub use save_product::SaveProductDto;
pub use update_category::UpdateCategoryDto;

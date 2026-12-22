//! VA-X2: decorators of `class-validator` for what the type of a field says.

use pravel_validation_macros::Validate;

/// Says twice what its types are.
#[derive(Validate)]
struct Dto {
    #[is_string]
    name: String,
    #[is_int]
    count: i64,
    #[is_number]
    price: f64,
    #[is_boolean]
    active: bool,
    #[is_array]
    tags: Vec<String>,
    #[is_enum]
    kind: String,
    #[is_optional]
    note: Option<String>,
}

/// Does nothing.
fn main() {}

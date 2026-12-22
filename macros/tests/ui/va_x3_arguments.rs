//! VA-X3: a rule with a missing argument.

use pravel_validation_macros::Validate;

/// Every rule without the values that it needs.
#[derive(Validate)]
struct Dto {
    #[min_length]
    a: String,
    #[max_length()]
    b: String,
    #[length(2)]
    c: String,
    #[matches]
    d: String,
    #[is_in]
    e: String,
    #[min]
    f: i64,
    #[max(message = "too big")]
    g: i64,
    #[array_min_size]
    h: Vec<u8>,
    #[array_max_size]
    i: Vec<u8>,
    #[validate_by(check)]
    j: u8,
    #[min_length = 3]
    k: String,
}

/// Does nothing.
fn main() {}

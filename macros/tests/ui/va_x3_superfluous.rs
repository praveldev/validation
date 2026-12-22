//! VA-X3: a rule with an argument too many, or with options that it does not have.

use pravel_validation_macros::Validate;

/// Every rule with something that it does not take.
#[derive(Validate)]
struct Dto {
    #[is_not_empty(true)]
    a: String,
    #[is_email("a@b.c")]
    b: String,
    #[is_url(1)]
    c: String,
    #[is_uuid(4)]
    d: String,
    #[is_positive(1)]
    e: i64,
    #[array_not_empty(1)]
    f: Vec<u8>,
    #[min_length(1, 2)]
    g: String,
    #[array_unique(first, second)]
    h: Vec<u8>,
    #[validate_by(check, "message", "more")]
    i: u8,
    #[min(1, always = true)]
    j: i64,
    #[min(1, each, each)]
    k: Vec<i64>,
    #[min(1, message = "a", message = "b")]
    l: i64,
    #[validate_by(check, message = "no")]
    m: u8,
    #[validate_nested(each)]
    n: Vec<u8>,
    #[validate_nested]
    #[validate_nested(skip)]
    o: u8,
}

/// Does nothing.
fn main() {}

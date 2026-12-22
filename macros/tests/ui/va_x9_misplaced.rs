//! VA-X9: a rule where it would be ignored.

use pravel_validation_macros::Validate;

/// Rules of a field on the struct.
#[derive(Validate)]
#[is_not_empty]
#[validate_nested]
#[validate_by(check, "no", each)]
struct Dto {
    name: String,
}

/// Does nothing.
fn main() {}

//! VA-X6: an argument that does not fit the field.

use pravel_validation_macros::Validate;

/// Returns whether a text is short. The field below is a number.
fn is_short(text: &str) -> bool {
    text.len() < 3
}

/// Wrong values and functions.
#[derive(Validate)]
struct Dto {
    #[validate_by(is_short, "must be short")]
    count: i64,
    #[min_length("3")]
    name: String,
    #[is_in("red")]
    colour: String,
}

/// Does nothing.
fn main() {}

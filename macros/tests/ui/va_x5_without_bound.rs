//! VA-X5: `validate_nested` on a parameter without the bound `Validate`.

use pravel_validation_macros::Validate;

/// A page of anything.
#[derive(Validate)]
struct Page<T> {
    #[validate_nested]
    items: Vec<T>,
}

/// Does nothing.
fn main() {}

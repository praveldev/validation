//! VA-X5: a field with a type parameter and no decision.

use pravel_validation_macros::Validate;

/// A page of anything.
#[derive(Validate)]
struct Page<T, const N: usize> {
    items: Vec<T>,
    first: Option<Box<T>>,
    raw: [u8; N],
}

/// Does nothing.
fn main() {}

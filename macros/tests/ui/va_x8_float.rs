//! VA-X8: a bound written as an integer on a number with a fraction.

use pravel_validation_macros::Validate;

/// A price.
#[derive(Validate)]
struct Dto {
    #[min(1)]
    price: f64,
}

/// Does nothing.
fn main() {}

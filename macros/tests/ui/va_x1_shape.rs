//! VA-X1: the derive on an enum, a union and a tuple struct.

use pravel_validation_macros::Validate;

/// An enum.
#[derive(Validate)]
enum Kind {
    /// The only one.
    One,
}

/// A union.
#[derive(Validate)]
union Raw {
    /// A number.
    number: u32,
}

/// A tuple struct.
#[derive(Validate)]
struct Id(#[min(1)] i64);

/// Does nothing.
fn main() {}

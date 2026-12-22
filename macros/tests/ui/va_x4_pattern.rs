//! VA-X4: a wrong regular expression, and one that is not written in quotes.

use pravel_validation_macros::Validate;

/// A pattern as a constant.
const CODE: &str = "^a$";

/// Two wrong patterns.
#[derive(Validate)]
struct Dto {
    #[matches("^([a-z]$")]
    open: String,
    #[matches("a{2,1}", message = "never")]
    backwards: String,
    #[matches(CODE)]
    constant: String,
}

/// Does nothing.
fn main() {}

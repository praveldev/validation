//! VA-X9: a misspelled rule, and a rule without the derive.

use pravel_validation_macros::Validate;

/// A misspelled rule.
#[derive(Validate)]
struct Dto {
    #[is_emial]
    contact: String,
}

/// No derive.
struct Plain {
    #[is_email]
    contact: String,
}

/// Does nothing.
fn main() {}

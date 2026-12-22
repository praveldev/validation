//! VA-X6: a rule on a field whose type it does not fit.

use pravel_validation_macros::Validate;

/// No rule fits its field.
#[derive(Validate)]
struct Dto {
    #[min_length(3)]
    count: i64,
    #[min(1)]
    name: String,
    #[array_not_empty]
    title: String,
    #[is_email]
    emails: Vec<String>,
    #[max_length(3, each)]
    single: String,
    #[array_unique]
    prices: Vec<f64>,
}

/// Does nothing.
fn main() {}

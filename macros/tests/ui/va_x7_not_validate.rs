//! VA-X7: `validate_nested` on types without rules.

use pravel_validation_macros::Validate;

/// Has no rule.
struct Address;

/// Says that types without rules have some.
#[derive(Validate)]
struct Dto {
    #[validate_nested]
    address: Address,
    #[validate_nested]
    previous: Vec<Address>,
}

/// Does nothing.
fn main() {}

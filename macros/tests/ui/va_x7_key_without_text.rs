//! VA-X7: `validate_nested` on maps that are not `Validate`, because their key has no `Display`.

use std::collections::{BTreeMap, HashMap};

use pravel_validation_macros::Validate;

/// Has no text.
#[derive(PartialEq, Eq, Hash)]
struct Currency;

/// Has a rule.
#[derive(Validate)]
struct Price {
    #[min(1)]
    amount: i64,
}

/// Asks for the rules of a map, also inside another one, where they would not be found without the attribute.
#[derive(Validate)]
struct Dto {
    #[validate_nested]
    prices: HashMap<Currency, Price>,
    #[validate_nested]
    countries: BTreeMap<String, HashMap<Currency, Price>>,
}

/// Does nothing.
fn main() {}

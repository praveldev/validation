//! Names that `#[derive(Validate)]` writes. Not part of the API.

use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    hash::BuildHasher,
    sync::Arc,
};

use pravel::Validate;

use crate::rules::{Property, Rules};

/// Finds out how the type of a field is validated (VA-5). Use it through three references, which is how the derive
/// calls it: `(&&&NestedProbe(&self.field)).__pravel_nested(&mut rules, "field")`. The compiler takes the first
/// trait that fits, and removes one reference for each next one: [`DetectNested`] for a type that is `Validate`,
/// [`DetectNumbered`] for a map whose key has no text, [`SkipNested`] for any other.
pub struct NestedProbe<'a, T: ?Sized>(pub &'a T);

/// Chosen for a field whose type is `Validate`.
pub trait DetectNested {
    /// Validates the field with `ValidateNested`, with `name` as its path.
    fn __pravel_nested(&self, rules: &mut Rules, name: &str);
}

impl<T: Validate + ?Sized> DetectNested for &&NestedProbe<'_, T> {
    /// Validates the field and puts its path in front of the messages.
    fn __pravel_nested(&self, rules: &mut Rules, name: &str) {
        rules.nested(name, self.0);
    }
}

/// Chosen for a field that is not `Validate` only because the key of a map has no `Display`.
pub trait DetectNumbered {
    /// Validates the field with `ValidateNested`, with `name` as its path.
    fn __pravel_nested(&self, rules: &mut Rules, name: &str);
}

impl<T: ValidateNumbered + ?Sized> DetectNumbered for &NestedProbe<'_, T> {
    /// Validates the field and puts its path in front of the messages.
    fn __pravel_nested(&self, rules: &mut Rules, name: &str) {
        rules.nested(name, &Numbered(self.0));
    }
}

/// Chosen for any other field.
pub trait SkipNested {
    /// Does nothing.
    fn __pravel_nested(&self, rules: &mut Rules, name: &str);
}

impl<T: ?Sized> SkipNested for NestedProbe<'_, T> {
    /// Does nothing.
    fn __pravel_nested(&self, _rules: &mut Rules, _name: &str) {}
}

/// Gives the property of a type that is not an `Option` the `is_optional` that the derive calls before every
/// `validate_by`. For an `Option`, the compiler takes the method of [`Property`] itself.
pub trait NotOptional: Sized {
    /// Changes nothing.
    // The name is that of the method of `Property`.
    #[allow(clippy::wrong_self_convention)]
    fn is_optional(self) -> Self {
        self
    }
}

impl<T: ?Sized> NotOptional for Property<'_, T> {}

/// A map that is validated without the text of its keys, and the containers of such a map.
pub trait ValidateNumbered {
    /// Returns the messages of the values, with the position of the entry in front: `[0] `.
    fn validate_numbered(&self) -> Vec<String>;
}

/// Makes a [`ValidateNumbered`] value `Validate`.
struct Numbered<'a, T: ?Sized>(&'a T);

impl<T: ValidateNumbered + ?Sized> Validate for Numbered<'_, T> {
    /// Validates the value by position.
    fn validate(&self) -> Vec<String> {
        self.0.validate_numbered()
    }
}

/// Puts `[position] ` in front of the messages of each entry.
fn number(entries: impl Iterator<Item = Vec<String>>) -> Vec<String> {
    entries
        .enumerate()
        .flat_map(|(position, messages)| {
            messages
                .into_iter()
                .map(move |message| format!("[{position}] {message}"))
        })
        .collect()
}

impl<K, V: Validate> ValidateNumbered for BTreeMap<K, V> {
    /// Validates each value, in the order of the keys.
    fn validate_numbered(&self) -> Vec<String> {
        number(self.values().map(Validate::validate))
    }
}

impl<K, V: Validate, S: BuildHasher> ValidateNumbered for HashMap<K, V, S> {
    /// Validates each value and sorts the messages. The position is the one in the iteration, which depends on the
    /// hasher.
    fn validate_numbered(&self) -> Vec<String> {
        let mut messages = number(self.values().map(Validate::validate));
        messages.sort();
        messages
    }
}

impl<T: ValidateNumbered> ValidateNumbered for Option<T> {
    /// Validates the value when there is one.
    fn validate_numbered(&self) -> Vec<String> {
        self.as_ref()
            .map(ValidateNumbered::validate_numbered)
            .unwrap_or_default()
    }
}

impl<T: ValidateNumbered + ?Sized> ValidateNumbered for Box<T> {
    /// Validates the boxed value.
    fn validate_numbered(&self) -> Vec<String> {
        (**self).validate_numbered()
    }
}

impl<T: ValidateNumbered + ?Sized> ValidateNumbered for Arc<T> {
    /// Validates the shared value.
    fn validate_numbered(&self) -> Vec<String> {
        (**self).validate_numbered()
    }
}

impl<T: ValidateNumbered> ValidateNumbered for [T] {
    /// Validates each item, with its index in front.
    fn validate_numbered(&self) -> Vec<String> {
        number(self.iter().map(ValidateNumbered::validate_numbered))
    }
}

impl<T: ValidateNumbered, const N: usize> ValidateNumbered for [T; N] {
    /// Validates each item, with its index in front.
    fn validate_numbered(&self) -> Vec<String> {
        self.as_slice().validate_numbered()
    }
}

impl<T: ValidateNumbered> ValidateNumbered for Vec<T> {
    /// Validates each item, with its index in front.
    fn validate_numbered(&self) -> Vec<String> {
        self.as_slice().validate_numbered()
    }
}

impl<T: ValidateNumbered> ValidateNumbered for VecDeque<T> {
    /// Validates each item, with its index in front.
    fn validate_numbered(&self) -> Vec<String> {
        number(self.iter().map(ValidateNumbered::validate_numbered))
    }
}

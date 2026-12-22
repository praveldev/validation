//! Rules over a list.

use std::{collections::HashSet, hash::Hash};

use super::Property;
use crate::values::AsItems;

impl<'r, T: ?Sized> Property<'r, T> {
    /// Tells whether one of the lists of the property breaks `holds`. A property without a list breaks nothing.
    fn list_breaks(&self, holds: impl Fn(&'r [T::Item]) -> bool) -> bool
    where
        T: AsItems,
    {
        self.values
            .iter()
            .filter_map(|value| value.as_items())
            .any(|items| !holds(items))
    }

    /// Checks that the list has an item (`ArrayNotEmpty`).
    pub fn array_not_empty(self) -> Self
    where
        T: AsItems,
    {
        let broken = self.list_breaks(|items| !items.is_empty());
        self.rule_after_name(broken, || "should not be empty".to_owned())
    }

    /// Checks that the list has at least `min` items (`ArrayMinSize`).
    pub fn array_min_size(self, min: usize) -> Self
    where
        T: AsItems,
    {
        let broken = self.list_breaks(|items| items.len() >= min);
        self.rule_after_name(broken, || format!("must contain at least {min} elements"))
    }

    /// Checks that the list has at most `max` items (`ArrayMaxSize`).
    pub fn array_max_size(self, max: usize) -> Self
    where
        T: AsItems,
    {
        let broken = self.list_breaks(|items| items.len() <= max);
        self.rule_after_name(broken, || {
            format!("must contain no more than {max} elements")
        })
    }

    /// Checks that no two items are equal (`ArrayUnique`).
    pub fn array_unique(self) -> Self
    where
        T: AsItems,
        T::Item: Eq + Hash + 'r,
    {
        self.array_unique_by(|item| item)
    }

    /// Checks that no two items have the same key (`ArrayUnique` with a function).
    pub fn array_unique_by<K: Eq + Hash>(self, key: impl Fn(&'r T::Item) -> K) -> Self
    where
        T: AsItems,
    {
        let broken = self.list_breaks(|items| {
            let mut seen = HashSet::new();
            items.iter().all(|item| seen.insert(key(item)))
        });
        self.rule(broken, |name| {
            format!("All {name}'s elements must be unique")
        })
    }
}

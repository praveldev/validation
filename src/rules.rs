//! The collector of messages and the rules of one property.

use pravel::Validate;

use crate::values::AsItems;

mod list;
mod number;
mod text;

/// Collects the messages of broken rules. What `#[derive(Validate)]` writes, and what one writes by hand.
#[derive(Default)]
pub struct Rules {
    messages: Vec<String>,
}

impl Rules {
    /// Starts without messages.
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts the rules of one property. `name` is its name in the JSON.
    pub fn property<'r, T: ?Sized>(&'r mut self, name: &'r str, value: &'r T) -> Property<'r, T> {
        Property {
            rules: self,
            name,
            values: vec![value],
            each: false,
            last: None,
        }
    }

    /// Starts rules for every item of a list (`{ each: true }`). A rule gives one message, however many items
    /// break it.
    pub fn each<'r, L: AsItems + ?Sized>(
        &'r mut self,
        name: &'r str,
        list: &'r L,
    ) -> Property<'r, L::Item> {
        Property {
            rules: self,
            name,
            values: list.as_items().unwrap_or_default().iter().collect(),
            each: true,
            last: None,
        }
    }

    /// Validates a nested value and puts its path in front of the messages (`ValidateNested`). An empty `name`
    /// adds no path, for a field with `#[serde(flatten)]`.
    pub fn nested<T: Validate + ?Sized>(&mut self, name: &str, value: &T) -> &mut Self {
        for message in value.validate() {
            self.messages.push(path(name, &message));
        }
        self
    }

    /// Adds `message` unless `holds`, for a rule over several properties.
    pub fn check(&mut self, holds: bool, message: impl Into<String>) -> &mut Self {
        if !holds {
            self.messages.push(message.into());
        }
        self
    }

    /// Returns the messages.
    pub fn finish(self) -> Vec<String> {
        self.messages
    }
}

/// Turns the prefixes of the containers into a path: `[0] quantity must ..` under `items` becomes
/// `items.0.quantity must ..`, and `city should not be empty` under `address` becomes
/// `address.city should not be empty`.
fn path(name: &str, message: &str) -> String {
    if name.is_empty() {
        return message.to_owned();
    }
    let mut steps = String::from(name);
    let mut rest = message;
    while let Some((step, after)) = rest
        .strip_prefix('[')
        .and_then(|inner| inner.split_once("] "))
    {
        steps.push('.');
        steps.push_str(step);
        rest = after;
    }
    format!("{steps}.{rest}")
}

/// The rules of one property. Each method checks one rule and returns the property for the next.
pub struct Property<'r, T: ?Sized> {
    rules: &'r mut Rules,
    name: &'r str,
    values: Vec<&'r T>,
    each: bool,
    last: Option<usize>,
}

impl<'r, T: ?Sized> Property<'r, T> {
    /// Checks a rule of the application (`ValidateBy`). `message` is used as it is. The function gets the value as
    /// it is, also `None`, unless [`is_optional`](Property::is_optional) comes before it. The derive writes that call.
    pub fn validate_by(mut self, holds: impl Fn(&T) -> bool, message: impl Into<String>) -> Self {
        self.last = None;
        if self.values.iter().any(|value| !holds(value)) {
            self.last = Some(self.rules.messages.len());
            self.rules.messages.push(message.into());
        }
        self
    }

    /// Replaces the message of the rule before it, if that is broken (`{ message }`).
    pub fn message(self, message: impl Into<String>) -> Self {
        if let Some(slot) = self
            .last
            .and_then(|index| self.rules.messages.get_mut(index))
        {
            *slot = message.into();
        }
        self
    }

    /// Notes the result of a rule. When it is broken, adds the message that `describe` writes from the name of
    /// the property, with `each value in ` in front for a rule over the items of a list (VA-4).
    fn rule(mut self, broken: bool, describe: impl FnOnce(&str) -> String) -> Self {
        self.last = None;
        if broken {
            let text = describe(self.name);
            let text = if self.each {
                format!("each value in {text}")
            } else {
                text
            };
            self.last = Some(self.rules.messages.len());
            self.rules.messages.push(text);
        }
        self
    }

    /// Notes the result of a rule whose message is the name and `tail`: `name must be a number`.
    fn rule_after_name(self, broken: bool, tail: impl FnOnce() -> String) -> Self {
        self.rule(broken, |name| format!("{name} {}", tail()))
    }
}

impl<T> Property<'_, Option<T>> {
    /// Leaves out `None`, so that the functions of the rules after it are not asked about a missing value
    /// (`IsOptional`). Only [`validate_by`](Property::validate_by) needs it: the other rules skip `None` themselves.
    pub fn is_optional(mut self) -> Self {
        self.values.retain(|value| value.is_some());
        self
    }
}

#[cfg(test)]
mod tests;

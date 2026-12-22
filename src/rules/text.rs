//! Rules over a text.

use std::net::Ipv4Addr;

use validator::{ValidateEmail, ValidateUrl};

use super::Property;
use crate::{pattern::Pattern, values::AsText};

impl<T: ?Sized> Property<'_, T> {
    /// Tells whether one of the texts of the property breaks `holds`. A property without a text breaks nothing.
    fn text_breaks(&self, holds: impl Fn(&str) -> bool) -> bool
    where
        T: AsText,
    {
        self.values
            .iter()
            .filter_map(|value| value.as_text())
            .any(|text| !holds(text))
    }

    /// Checks that the text is not empty (`IsNotEmpty`).
    pub fn is_not_empty(self) -> Self
    where
        T: AsText,
    {
        let broken = self.text_breaks(|text| !text.is_empty());
        self.rule_after_name(broken, || "should not be empty".to_owned())
    }

    /// Checks that the text has at least `min` characters (`MinLength`).
    pub fn min_length(self, min: usize) -> Self
    where
        T: AsText,
    {
        let broken = self.text_breaks(|text| text.chars().count() >= min);
        self.rule_after_name(broken, || {
            format!("must be longer than or equal to {min} characters")
        })
    }

    /// Checks that the text has at most `max` characters (`MaxLength`).
    pub fn max_length(self, max: usize) -> Self
    where
        T: AsText,
    {
        let broken = self.text_breaks(|text| text.chars().count() <= max);
        self.rule_after_name(broken, || {
            format!("must be shorter than or equal to {max} characters")
        })
    }

    /// Checks that the text has from `min` to `max` characters (`Length`). The message names the bound that is
    /// broken.
    pub fn length(self, min: usize, max: usize) -> Self
    where
        T: AsText,
    {
        let too_short = self.text_breaks(|text| text.chars().count() >= min);
        let broken = too_short || self.text_breaks(|text| text.chars().count() <= max);
        self.rule_after_name(broken, || {
            if too_short {
                format!("must be longer than or equal to {min} characters")
            } else {
                format!("must be shorter than or equal to {max} characters")
            }
        })
    }

    /// Checks that the text is an email address (`IsEmail`), with a dot in its domain. An IP address is not accepted
    /// as the domain, with or without brackets.
    pub fn is_email(self) -> Self
    where
        T: AsText,
    {
        let broken = self.text_breaks(is_email);
        self.rule_after_name(broken, || "must be an email".to_owned())
    }

    /// Checks that the text is a URL with the scheme `http`, `https` or `ftp` and a dot in its host (`IsUrl`).
    pub fn is_url(self) -> Self
    where
        T: AsText,
    {
        let broken = self.text_breaks(is_url);
        self.rule_after_name(broken, || "must be a URL address".to_owned())
    }

    /// Checks that the text is a UUID of any version (`IsUUID`).
    pub fn is_uuid(self) -> Self
    where
        T: AsText,
    {
        let broken = self.text_breaks(is_uuid);
        self.rule_after_name(broken, || "must be a UUID".to_owned())
    }

    /// Checks the text against a pattern, anywhere in it unless the pattern has anchors (`Matches`). The message shows
    /// it as JavaScript does: `country must match /^[A-Z]{2}$/ regular expression`, with `\/` for a slash inside.
    pub fn matches(self, pattern: &Pattern) -> Self
    where
        T: AsText,
    {
        let broken = self.text_breaks(|text| pattern.is_match(text));
        self.rule_after_name(broken, || {
            format!("must match {} regular expression", pattern.literal())
        })
    }

    /// Checks that the text is one of `allowed` (`IsIn`). The message lists them: `.. values: red, green`.
    pub fn is_in(self, allowed: &[&str]) -> Self
    where
        T: AsText,
    {
        let broken = self.text_breaks(|text| allowed.contains(&text));
        self.rule_after_name(broken, || {
            format!(
                "must be one of the following values: {}",
                allowed.join(", ")
            )
        })
    }
}

/// Tells whether `text` is an email address and its domain is a name with a dot, as `class-validator` asks for by
/// default. `validator` also accepts an IP address, with or without brackets.
fn is_email(text: &str) -> bool {
    text.validate_email()
        && text.rsplit_once('@').is_some_and(|(_, domain)| {
            domain.contains('.') && !domain.ends_with(']') && domain.parse::<Ipv4Addr>().is_err()
        })
}

/// Tells whether `text` is a URL with the scheme `http`, `https` or `ftp`, and a dot in the host.
fn is_url(text: &str) -> bool {
    // The parser of `validator` trims or drops these characters, so it would accept a text that is not itself a URL.
    let is_refused = |character: char| {
        character.is_whitespace() || character.is_control() || matches!(character, '<' | '>')
    };
    if text.contains(is_refused) || !text.validate_url() {
        return false;
    }
    let Some((scheme, rest)) = text.split_once("://") else {
        return false;
    };
    if !["http", "https", "ftp"]
        .iter()
        .any(|allowed| scheme.eq_ignore_ascii_case(allowed))
    {
        return false;
    }
    let authority = rest.split(['/', '\\', '?', '#']).next().unwrap_or_default();
    let host = authority.rsplit('@').next().unwrap_or_default();
    let host = host.split(':').next().unwrap_or_default();
    host.contains('.')
}

/// Tells whether `text` is a UUID of any version: 8-4-4-4-12 hexadecimal digits.
fn is_uuid(text: &str) -> bool {
    text.chars().count() == 36
        && text.chars().enumerate().all(|(index, character)| {
            if matches!(index, 8 | 13 | 18 | 23) {
                character == '-'
            } else {
                character.is_ascii_hexdigit()
            }
        })
}

//! A regular expression that is compiled at its first use.

use std::sync::OnceLock;

use regex::Regex;

/// A regular expression, compiled at its first use.
pub struct Pattern {
    source: &'static str,
    regex: OnceLock<Option<Regex>>,
}

impl Pattern {
    /// Names the expression. Usable in a `static`.
    pub const fn new(source: &'static str) -> Self {
        Self {
            source,
            regex: OnceLock::new(),
        }
    }

    /// Returns the expression as JavaScript prints it: between slashes, and with `\/` for a slash that is neither
    /// escaped nor in a character class.
    pub(crate) fn literal(&self) -> String {
        let mut literal = String::from("/");
        let (mut is_escaped, mut is_in_class) = (false, false);
        for character in self.source.chars() {
            match character {
                _ if is_escaped => {}
                '/' if !is_in_class => literal.push('\\'),
                '[' => is_in_class = true,
                ']' => is_in_class = false,
                _ => {}
            }
            is_escaped = character == '\\' && !is_escaped;
            literal.push(character);
        }
        literal.push('/');
        literal
    }

    /// Tells whether the pattern is found in `text`, anywhere in it unless the pattern has anchors. A pattern that
    /// does not compile matches nothing, and is logged as an error once (VA-10).
    pub(crate) fn is_match(&self, text: &str) -> bool {
        let compiled = self.regex.get_or_init(|| match Regex::new(self.source) {
            Ok(regex) => Some(regex),
            Err(error) => {
                tracing::error!(pattern = self.source, %error, "a validation pattern does not compile");
                None
            }
        });
        compiled.as_ref().is_some_and(|regex| regex.is_match(text))
    }
}

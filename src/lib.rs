//! Validation rules for pravel, the counterpart of `class-validator` with `ValidationPipe`.
//!
//! `#[derive(Validate)]` states the rules of a DTO as attributes on its fields:
//!
//! ```
//! use pravel_validation::Validate;
//!
//! #[derive(Validate)]
//! struct Signup {
//!     #[is_not_empty]
//!     name: String,
//!     #[min(18)]
//!     age: u8,
//! }
//!
//! let messages = Signup { name: String::new(), age: 12 }.validate();
//! assert_eq!(messages, ["name should not be empty", "age must not be less than 18"]);
//! ```
//!
//! [`Rules`] collects the messages of broken rules. The derive writes its calls, and the same calls can be written
//! by hand:
//!
//! ```
//! use pravel::Validate;
//! use pravel_validation::Rules;
//!
//! struct Signup {
//!     name: String,
//!     age: u8,
//! }
//!
//! impl Validate for Signup {
//!     /// Checks the name and the age.
//!     fn validate(&self) -> Vec<String> {
//!         let mut rules = Rules::new();
//!         rules.property("name", &self.name).is_not_empty();
//!         rules.property("age", &self.age).min(18);
//!         rules.finish()
//!     }
//! }
//!
//! let messages = Signup { name: String::new(), age: 12 }.validate();
//! assert_eq!(messages, ["name should not be empty", "age must not be less than 18"]);
//! ```
//!
//! A handler that takes a type with `Validate` answers 400 with the list of messages, as `ValidationPipe` of
//! NestJS does. A value of `None` breaks no rule (`IsOptional`). Rules over text, numbers and lists are the
//! methods of [`Property`].

#[doc(hidden)]
pub mod __private;
mod pattern;
mod rules;
mod values;

pub use pattern::Pattern;
pub use pravel::Validate;
pub use pravel_validation_macros::Validate;
pub use rules::{Property, Rules};
pub use values::{AsItems, AsNumber, AsText};

/// Compiles the Rust blocks of the README as doctests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;

/// Compiles the Rust blocks of the agent skill as doctests.
#[cfg(doctest)]
#[doc = include_str!("../skills/pravel-validation/SKILL.md")]
pub struct SkillDoctests;

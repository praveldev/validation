//! The traits that tell what a rule can check: a text, a number or a list.

use std::{borrow::Cow, fmt::Display};

/// A type with a text: `str`, `String`, `Box<str>`, `Cow<str>`, `&T` and `Option<T>`. Implement it for a type of
/// yours.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a text",
    label = "this rule checks a text",
    note = "this rule checks a text. For another type, use `#[validate_by(function, \"message\")]`"
)]
pub trait AsText {
    /// Returns the text, or `None` when there is none to check.
    fn as_text(&self) -> Option<&str>;
}

impl AsText for str {
    /// Returns the text itself.
    fn as_text(&self) -> Option<&str> {
        Some(self)
    }
}

impl AsText for String {
    /// Returns the text itself.
    fn as_text(&self) -> Option<&str> {
        Some(self)
    }
}

impl AsText for Box<str> {
    /// Returns the text itself.
    fn as_text(&self) -> Option<&str> {
        Some(self)
    }
}

impl AsText for Cow<'_, str> {
    /// Returns the text itself.
    fn as_text(&self) -> Option<&str> {
        Some(self)
    }
}

impl<T: AsText + ?Sized> AsText for &T {
    /// Returns the text of the referenced value.
    fn as_text(&self) -> Option<&str> {
        (**self).as_text()
    }
}

impl<T: AsText> AsText for Option<T> {
    /// Returns the text of the value, or `None` when there is no value.
    fn as_text(&self) -> Option<&str> {
        self.as_ref().and_then(AsText::as_text)
    }
}

/// A type with a number: the integers, `f32`, `f64` and `Option` of them.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a number",
    label = "this rule checks a number",
    note = "this rule checks a number. For another type, use `#[validate_by(function, \"message\")]`"
)]
pub trait AsNumber {
    /// What it is compared with.
    type Number: PartialOrd + Display + Default + Copy;

    /// Returns the number, or `None` when there is none to check.
    fn as_number(&self) -> Option<Self::Number>;
}

/// Implements [`AsNumber`] for number types and for `Option` of them. A blanket implementation would overlap with
/// the one for `Option`.
macro_rules! as_number {
    ($($ty:ty),+) => {
        $(
            impl AsNumber for $ty {
                type Number = $ty;

                /// Returns the number itself.
                fn as_number(&self) -> Option<$ty> {
                    Some(*self)
                }
            }

            impl AsNumber for Option<$ty> {
                type Number = $ty;

                /// Returns the number, or `None` when there is no value.
                fn as_number(&self) -> Option<$ty> {
                    *self
                }
            }
        )+
    };
}

as_number!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
);

/// A list: `Vec<T>`, `[T]`, `[T; N]` and `Option` of them.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is not a list",
    label = "this rule checks a list",
    note = "this rule checks a list. For another type, use `#[validate_by(function, \"message\")]`"
)]
pub trait AsItems {
    /// The type of an item.
    type Item;

    /// Returns the items, or `None` when there is no list to check.
    fn as_items(&self) -> Option<&[Self::Item]>;
}

impl<T> AsItems for [T] {
    type Item = T;

    /// Returns the items themselves.
    fn as_items(&self) -> Option<&[T]> {
        Some(self)
    }
}

impl<T> AsItems for Vec<T> {
    type Item = T;

    /// Returns the items as a slice.
    fn as_items(&self) -> Option<&[T]> {
        Some(self.as_slice())
    }
}

impl<T, const N: usize> AsItems for [T; N] {
    type Item = T;

    /// Returns the items as a slice.
    fn as_items(&self) -> Option<&[T]> {
        Some(self.as_slice())
    }
}

impl<L: AsItems> AsItems for Option<L> {
    type Item = L::Item;

    /// Returns the items of the list, or `None` when there is no list.
    fn as_items(&self) -> Option<&[L::Item]> {
        self.as_ref().and_then(AsItems::as_items)
    }
}

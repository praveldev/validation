//! Rules over a number.

use super::Property;
use crate::values::AsNumber;

impl<T: ?Sized> Property<'_, T> {
    /// Tells whether one of the numbers of the property breaks `holds`. A property without a number breaks
    /// nothing. `NaN` breaks every comparison (VA-8).
    fn number_breaks(&self, holds: impl Fn(T::Number) -> bool) -> bool
    where
        T: AsNumber,
    {
        self.values
            .iter()
            .filter_map(|value| value.as_number())
            .any(|number| !holds(number))
    }

    /// Checks that the number is not less than `min` (`Min`).
    pub fn min(self, min: T::Number) -> Self
    where
        T: AsNumber,
    {
        let broken = self.number_breaks(|number| number >= min);
        self.rule_after_name(broken, || format!("must not be less than {min}"))
    }

    /// Checks that the number is not greater than `max` (`Max`).
    pub fn max(self, max: T::Number) -> Self
    where
        T: AsNumber,
    {
        let broken = self.number_breaks(|number| number <= max);
        self.rule_after_name(broken, || format!("must not be greater than {max}"))
    }

    /// Checks that the number is greater than zero (`IsPositive`).
    pub fn is_positive(self) -> Self
    where
        T: AsNumber,
    {
        let broken = self.number_breaks(|number| number > T::Number::default());
        self.rule_after_name(broken, || "must be a positive number".to_owned())
    }
}

use crate::error::EconomyError;

#[derive(Debug, Clone, Copy, Default, PartialEq, PartialOrd)]
pub struct Quantity(f64);

impl Quantity {
    pub const ZERO: Self = Self(0.0);
    pub const ONE: Self = Self(1.0);

    pub fn new(value: f64) -> Result<Self, EconomyError> {
        if !value.is_finite() || value < 0.0 {
            return Err(EconomyError::InvalidQuantity(value));
        }

        Ok(Self(value))
    }

    pub fn value(self) -> f64 {
        self.0
    }

    pub fn is_zero(self) -> bool {
        self.0 == 0.0
    }

    pub fn checked_add(self, other: Self) -> Result<Self, EconomyError> {
        Self::new(self.0 + other.0)
    }

    pub fn checked_sub(self, other: Self) -> Result<Self, EconomyError> {
        Self::new(self.0 - other.0)
    }

    pub fn checked_mul(self, multiplier: f64) -> Result<Self, EconomyError> {
        Self::new(self.0 * multiplier)
    }
}

impl std::fmt::Display for Quantity {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(formatter)
    }
}

impl<'de> serde::Deserialize<'de> for Quantity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <f64 as serde::Deserialize>::deserialize(deserializer)?;
        Self::new(value).map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_positive_quantity() {
        assert_eq!(Quantity::new(10.0), Ok(Quantity(10.0)));
    }

    #[test]
    fn accepts_zero() {
        assert_eq!(Quantity::new(0.0), Ok(Quantity::ZERO));
    }

    #[test]
    fn rejects_negative_quantity() {
        assert!(Quantity::new(-1.0).is_err());
    }

    #[test]
    fn rejects_non_finite_quantity() {
        assert!(Quantity::new(f64::NAN).is_err());
        assert!(Quantity::new(f64::INFINITY).is_err());
    }

    #[test]
    fn adds_quantities() {
        assert_eq!(
            Quantity(10.0).checked_add(Quantity(5.0)),
            Ok(Quantity(15.0))
        );
    }

    #[test]
    fn rejects_subtraction_below_zero() {
        assert!(Quantity(5.0).checked_sub(Quantity(10.0)).is_err());
    }

    #[test]
    fn rejects_overflow() {
        assert!(Quantity(f64::MAX).checked_mul(2.0).is_err());
    }
}

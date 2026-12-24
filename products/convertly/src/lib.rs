//! Convertly unit conversion.

mod ui;

pub use ui::ConvertlyWorkspace;

/// Supported unit choices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    /// Meters.
    Meter,
    /// Kilometers.
    Kilometer,
    /// Miles.
    Mile,
    /// Grams.
    Gram,
    /// Kilograms.
    Kilogram,
    /// Pounds.
    Pound,
    /// Celsius.
    Celsius,
    /// Fahrenheit.
    Fahrenheit,
    /// Liters.
    Liter,
    /// US gallons.
    Gallon,
}

impl Unit {
    /// User-facing unit label.
    pub fn label(self) -> &'static str {
        match self {
            Self::Meter => "Meters",
            Self::Kilometer => "Kilometers",
            Self::Mile => "Miles",
            Self::Gram => "Grams",
            Self::Kilogram => "Kilograms",
            Self::Pound => "Pounds",
            Self::Celsius => "Celsius",
            Self::Fahrenheit => "Fahrenheit",
            Self::Liter => "Liters",
            Self::Gallon => "US gallons",
        }
    }

    /// Converts a value between units in the same dimension.
    pub fn convert(self, value: f64, target: Self) -> Option<f64> {
        let canonical = match self {
            Self::Meter => value,
            Self::Kilometer => value * 1000.0,
            Self::Mile => value * 1609.344,
            Self::Gram => value,
            Self::Kilogram => value * 1000.0,
            Self::Pound => value * 453.59237,
            Self::Celsius => value,
            Self::Fahrenheit => (value - 32.0) * 5.0 / 9.0,
            Self::Liter => value,
            Self::Gallon => value * 3.785411784,
        };
        let result = match target {
            Self::Meter => canonical,
            Self::Kilometer => canonical / 1000.0,
            Self::Mile => canonical / 1609.344,
            Self::Gram => canonical,
            Self::Kilogram => canonical / 1000.0,
            Self::Pound => canonical / 453.59237,
            Self::Celsius => canonical,
            Self::Fahrenheit => canonical * 9.0 / 5.0 + 32.0,
            Self::Liter => canonical,
            Self::Gallon => canonical / 3.785411784,
        };
        (self.dimension() == target.dimension() && result.is_finite()).then_some(result)
    }

    fn dimension(self) -> u8 {
        match self {
            Self::Meter | Self::Kilometer | Self::Mile => 0,
            Self::Gram | Self::Kilogram | Self::Pound => 1,
            Self::Celsius | Self::Fahrenheit => 2,
            Self::Liter | Self::Gallon => 3,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_and_rejects_mismatched_dimensions() {
        assert_eq!(Unit::Kilometer.convert(2.0, Unit::Meter), Some(2000.0));
        assert!((Unit::Celsius.convert(0.0, Unit::Fahrenheit).unwrap() - 32.0).abs() < 1e-10);
        assert_eq!(Unit::Meter.convert(1.0, Unit::Gram), None);
    }
}

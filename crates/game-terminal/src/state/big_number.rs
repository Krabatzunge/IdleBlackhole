use std::fmt;

/// Large number representation for idle game values
/// Can represent numbers up to ~10^308 using f64
#[derive(Clone, Copy, Debug)]
pub struct BigNumber {
    /// Mantissa (the significant digits)
    pub mantissa: f64,
    /// Exponent (power of 10)
    pub exponent: i32,
}

impl BigNumber {
    pub fn new(mantissa: f64, exponent: i32) -> Self {
        let mut num = Self { mantissa, exponent };
        num.normalize();
        num
    }

    pub fn zero() -> Self {
        Self {
            mantissa: 0.0,
            exponent: 0,
        }
    }

    pub fn from_f64(value: f64) -> Self {
        if value == 0.0 {
            return Self::zero();
        }

        let exponent = value.abs().log10().floor() as i32;
        let mantissa = value / 10_f64.powi(exponent);

        Self::new(mantissa, exponent)
    }

    pub const fn from_f64_const(value: f64) -> Self {
        if value == 0.0 {
            return Self {
                mantissa: 0.0,
                exponent: 0,
            };
        }

        // Manual log10 approximation for const fn
        let mut abs_value = if value < 0.0 { -value } else { value };
        let mut exponent = 0i32;

        // Scale up if needed
        while abs_value < 1.0 {
            abs_value *= 10.0;
            exponent -= 1;
        }

        // Scale down if needed
        while abs_value >= 10.0 {
            abs_value /= 10.0;
            exponent += 1;
        }

        let mantissa = if value < 0.0 { -abs_value } else { abs_value };

        Self { mantissa, exponent }
    }

    /// Normalize the number to keep mantissa between 1.0 and 10.0
    fn normalize(&mut self) {
        if self.mantissa == 0.0 {
            self.exponent = 0;
            return;
        }

        while self.mantissa.abs() >= 10.0 {
            self.mantissa /= 10.0;
            self.exponent += 1;
        }

        while self.mantissa.abs() < 1.0 && self.mantissa != 0.0 {
            self.mantissa *= 10.0;
            self.exponent -= 1;
        }
    }

    pub fn add(&self, other: &BigNumber) -> BigNumber {
        if self.mantissa == 0.0 {
            return *other;
        }
        if other.mantissa == 0.0 {
            return *self;
        }

        let exp_diff = self.exponent - other.exponent;

        if exp_diff.abs() > 15 {
            // If difference is too large, just return the larger number
            if exp_diff > 0 {
                *self
            } else {
                *other
            }
        } else {
            // When adding, we align to the smaller exponent
            let (mantissa, base_exponent) = if exp_diff >= 0 {
                // self has larger exponent, align self to other's exponent
                (self.mantissa * 10_f64.powi(exp_diff) + other.mantissa, other.exponent)
            } else {
                // other has larger exponent, align other to self's exponent
                (self.mantissa + other.mantissa * 10_f64.powi(-exp_diff), self.exponent)
            };
            BigNumber::new(mantissa, base_exponent)
        }
    }

    pub fn multiply(&self, other: &BigNumber) -> BigNumber {
        BigNumber::new(
            self.mantissa * other.mantissa,
            self.exponent + other.exponent,
        )
    }

    pub fn can_afford(&self, cost: &BigNumber) -> bool {
        if self.exponent > cost.exponent {
            true
        } else if self.exponent < cost.exponent {
            false
        } else {
            self.mantissa >= cost.mantissa
        }
    }

    pub fn subtract(&self, other: &BigNumber) -> BigNumber {
        if other.mantissa == 0.0 {
            return *self;
        }

        let exp_diff = self.exponent - other.exponent;

        if exp_diff > 15 {
            return *self;
        }

        // When subtracting, align to the smaller exponent (same as addition)
        let (mantissa, base_exponent) = if exp_diff >= 0 {
            // self has larger exponent, align self to other's exponent
            (self.mantissa * 10_f64.powi(exp_diff) - other.mantissa, other.exponent)
        } else {
            // other has larger exponent, align other to self's exponent
            (self.mantissa - other.mantissa * 10_f64.powi(-exp_diff), self.exponent)
        };

        let mut result = BigNumber::new(mantissa, base_exponent);
        if result.mantissa < 0.0 {
            result = BigNumber::zero();
        }
        result
    }
}

impl fmt::Display for BigNumber {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.mantissa == 0.0 {
            return write!(f, "0");
        }

        if self.exponent < 6 {
            // For small numbers, display normally
            let value = self.mantissa * 10_f64.powi(self.exponent);
            if self.exponent < 0 {
                write!(f, "{:.2}", value)
            } else {
                write!(f, "{:.0}", value)
            }
        } else {
            // For large numbers, use scientific notation with suffix
            let suffixes = [
                ("", 0),
                ("K", 3),
                ("M", 6),
                ("B", 9),
                ("T", 12),
                ("Qa", 15),
                ("Qi", 18),
                ("Sx", 21),
                ("Sp", 24),
                ("Oc", 27),
                ("No", 30),
                ("Dc", 33),
            ];

            for i in (0..suffixes.len()).rev() {
                if self.exponent >= suffixes[i].1 {
                    let adjusted_mantissa =
                        self.mantissa * 10_f64.powi(self.exponent - suffixes[i].1);
                    return write!(f, "{:.2}{}", adjusted_mantissa, suffixes[i].0);
                }
            }

            // For extremely large numbers, fall back to scientific notation
            write!(f, "{:.2}e{}", self.mantissa, self.exponent)
        }
    }
}
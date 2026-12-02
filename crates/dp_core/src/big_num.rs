//! Arbitrary-magnitude decimal numbers for incremental progress.

use std::cmp::Ordering;
use std::fmt;
use std::ops::{Add, Mul, Neg, Sub};

use crate::error::{CoreError, CoreResult};

/// Below this difference the smaller operand cannot affect the mantissa.
const PRECISION_WINDOW: i32 = 17;

/// Suffix tiers used by [`BigNum::format_short`].
const SUFFIXES: [&str; 4] = ["", "K", "M", "B"];

/// A number stored as a normalized mantissa and a base-10 exponent.
///
/// The value is `mantissa * 10^exponent` with `1 <= |mantissa| < 10`, so the
/// type keeps working long after `f64` or `u64` would overflow.
#[derive(Debug, Clone, Copy)]
pub struct BigNum {
    mantissa: f64,
    exponent: i32,
}

impl BigNum {
    /// Additive identity.
    pub const ZERO: Self = Self {
        mantissa: 0.0,
        exponent: 0,
    };

    /// Creates a normalized value.
    pub fn new(mantissa: f64, exponent: i32) -> CoreResult<Self> {
        if !mantissa.is_finite() {
            return Err(CoreError::NonFinite);
        }
        if mantissa == 0.0 {
            return Ok(Self::ZERO);
        }

        let mut mantissa = mantissa;
        let mut exponent = exponent;
        while mantissa.abs() >= 10.0 {
            mantissa /= 10.0;
            exponent = exponent.saturating_add(1);
        }
        while mantissa.abs() < 1.0 {
            mantissa *= 10.0;
            exponent = exponent.saturating_sub(1);
        }

        Ok(Self { mantissa, exponent })
    }

    /// Creates a value from an `f64`.
    pub fn from_f64(value: f64) -> CoreResult<Self> {
        Self::new(value, 0)
    }

    /// Creates a value from an unsigned integer.
    pub fn from_u64(value: u64) -> Self {
        Self::new(value as f64, 0).unwrap_or(Self::ZERO)
    }

    /// One.
    pub fn one() -> Self {
        Self {
            mantissa: 1.0,
            exponent: 0,
        }
    }

    /// Normalized mantissa in `1..10` (or zero).
    pub fn mantissa(&self) -> f64 {
        self.mantissa
    }

    /// Base-10 exponent.
    pub fn exponent(&self) -> i32 {
        self.exponent
    }

    /// Best-effort conversion to `f64`; may be infinite for huge values.
    pub fn to_f64(&self) -> f64 {
        self.mantissa * 10_f64.powi(self.exponent)
    }

    /// Whether the value is exactly zero.
    pub fn is_zero(&self) -> bool {
        self.mantissa == 0.0
    }

    /// Addition.
    pub fn checked_add(&self, other: &Self) -> Self {
        if self.is_zero() {
            return *other;
        }
        if other.is_zero() {
            return *self;
        }

        let (larger, smaller) = if self.exponent >= other.exponent {
            (*self, *other)
        } else {
            (*other, *self)
        };
        let gap = larger.exponent - smaller.exponent;
        if gap > PRECISION_WINDOW {
            return larger;
        }

        let mantissa = larger.mantissa + smaller.mantissa * 10_f64.powi(-gap);
        Self::new(mantissa, larger.exponent).unwrap_or(Self::ZERO)
    }

    /// Subtraction.
    pub fn checked_sub(&self, other: &Self) -> Self {
        self.checked_add(&-*other)
    }

    /// Multiplication.
    pub fn checked_mul(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::ZERO;
        }
        Self::new(
            self.mantissa * other.mantissa,
            self.exponent.saturating_add(other.exponent),
        )
        .unwrap_or(Self::ZERO)
    }

    /// Division; fails on a zero divisor.
    pub fn checked_div(&self, other: &Self) -> CoreResult<Self> {
        if other.is_zero() {
            return Err(CoreError::DivisionByZero);
        }
        if self.is_zero() {
            return Ok(Self::ZERO);
        }
        Self::new(
            self.mantissa / other.mantissa,
            self.exponent.saturating_sub(other.exponent),
        )
    }

    /// Raises the value to an integer power.
    pub fn powi(&self, exponent: i32) -> CoreResult<Self> {
        if exponent == 0 {
            return Ok(Self::one());
        }
        if self.is_zero() {
            return if exponent < 0 {
                Err(CoreError::DivisionByZero)
            } else {
                Ok(Self::ZERO)
            };
        }

        let negative = exponent < 0;
        let mut remaining = exponent.unsigned_abs();
        let mut result = Self::one();
        let mut base = *self;

        while remaining > 0 {
            if remaining & 1 == 1 {
                result = result.checked_mul(&base);
            }
            remaining >>= 1;
            if remaining > 0 {
                base = base.checked_mul(&base);
            }
        }

        if negative {
            Self::one().checked_div(&result)
        } else {
            Ok(result)
        }
    }

    /// Human-readable form: `1.2K`, `3.4M`, `5.6B`, then scientific notation.
    pub fn format_short(&self) -> String {
        if self.is_zero() {
            return String::from("0");
        }

        let sign = if self.mantissa < 0.0 { "-" } else { "" };
        let mantissa = self.mantissa.abs();

        if self.exponent >= 12 {
            return format!("{sign}{mantissa:.2}e{}", self.exponent);
        }

        if self.exponent < 3 {
            let value = mantissa * 10_f64.powi(self.exponent);
            if (value - value.round()).abs() < 1e-9 {
                return format!("{sign}{}", value.round() as i64);
            }
            return format!("{sign}{value:.1}");
        }

        let mut tier = (self.exponent / 3) * 3;
        let mut scaled = mantissa * 10_f64.powi(self.exponent - tier);
        if scaled >= 999.95 {
            tier += 3;
            if tier >= 12 {
                return format!("{sign}{mantissa:.2}e{}", self.exponent);
            }
            scaled = mantissa * 10_f64.powi(self.exponent - tier);
        }

        format!("{sign}{scaled:.1}{}", SUFFIXES[(tier / 3) as usize])
    }

    /// Text form used for SQLite `TEXT` columns.
    pub fn to_storage_string(&self) -> String {
        format!("{}e{}", self.mantissa, self.exponent)
    }

    /// Parses plain (`1234`) or scientific (`1.5e6`) text.
    pub fn parse(text: &str) -> CoreResult<Self> {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidNumber(text.to_owned()));
        }

        let (mantissa_text, exponent_text) = match trimmed.split_once('e') {
            Some(parts) => (parts.0, Some(parts.1)),
            None => match trimmed.split_once('E') {
                Some(parts) => (parts.0, Some(parts.1)),
                None => (trimmed, None),
            },
        };

        let invalid = || CoreError::InvalidNumber(text.to_owned());
        let mantissa: f64 = mantissa_text.parse().map_err(|_| invalid())?;
        let exponent: i32 = match exponent_text {
            Some(value) => value.parse().map_err(|_| invalid())?,
            None => 0,
        };

        Self::new(mantissa, exponent).map_err(|_| invalid())
    }
}

impl Add for BigNum {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self.checked_add(&rhs)
    }
}

impl Sub for BigNum {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self.checked_sub(&rhs)
    }
}

impl Mul for BigNum {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        self.checked_mul(&rhs)
    }
}

impl Neg for BigNum {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.mantissa, self.exponent).unwrap_or(Self::ZERO)
    }
}

impl PartialEq for BigNum {
    fn eq(&self, other: &Self) -> bool {
        match (self.is_zero(), other.is_zero()) {
            (true, true) => true,
            (false, false) => {
                self.exponent == other.exponent && (self.mantissa - other.mantissa).abs() <= 1e-12
            }
            _ => false,
        }
    }
}

impl PartialOrd for BigNum {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        if self == other {
            return Some(Ordering::Equal);
        }
        if self.is_zero() {
            return Some(if other.mantissa > 0.0 {
                Ordering::Less
            } else {
                Ordering::Greater
            });
        }
        if other.is_zero() {
            return Some(if self.mantissa > 0.0 {
                Ordering::Greater
            } else {
                Ordering::Less
            });
        }
        if self.mantissa.is_sign_positive() != other.mantissa.is_sign_positive() {
            return Some(if self.mantissa.is_sign_positive() {
                Ordering::Greater
            } else {
                Ordering::Less
            });
        }

        let mut ordering = self.exponent.cmp(&other.exponent);
        if ordering == Ordering::Equal {
            ordering = self.mantissa.partial_cmp(&other.mantissa)?;
        }
        Some(if self.mantissa.is_sign_positive() {
            ordering
        } else {
            ordering.reverse()
        })
    }
}

impl fmt::Display for BigNum {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.format_short())
    }
}

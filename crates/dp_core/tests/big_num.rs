//! Integration tests for the `big_num` module.

use dp_core::big_num::BigNum;
use dp_core::CoreError;

#[test]
fn normalizes_mantissa_into_unit_decade() {
    let value = BigNum::new(1234.0, 0).expect("finite input");
    assert!((value.mantissa() - 1.234).abs() < 1e-12);
    assert_eq!(value.exponent(), 3);
}

#[test]
fn constructs_from_integers_and_floats() {
    assert_eq!(BigNum::from_u64(0).to_string(), "0");
    assert_eq!(BigNum::from_u64(999).to_string(), "999");
    assert_eq!(BigNum::from_f64(2.5).expect("finite input").mantissa(), 2.5);
}

#[test]
fn rejects_non_finite_values() {
    assert_eq!(BigNum::from_f64(f64::NAN), Err(CoreError::NonFinite));
    assert_eq!(BigNum::from_f64(f64::INFINITY), Err(CoreError::NonFinite));
}

#[test]
fn formats_short_human_numbers() {
    assert_eq!(BigNum::from_u64(0).format_short(), "0");
    assert_eq!(BigNum::from_u64(999).format_short(), "999");
    assert_eq!(BigNum::from_u64(1_200).format_short(), "1.2K");
    assert_eq!(BigNum::from_u64(1_000_000).format_short(), "1.0M");
    assert_eq!(BigNum::from_u64(5_600_000_000).format_short(), "5.6B");
    assert_eq!(
        BigNum::new(1.23, 12).expect("finite input").format_short(),
        "1.23e12"
    );
}

#[test]
fn rounding_carries_into_the_next_suffix() {
    assert_eq!(BigNum::from_u64(999_999).format_short(), "1.0M");
}

#[test]
fn formats_negative_numbers() {
    assert_eq!(
        BigNum::from_f64(-1200.0)
            .expect("finite input")
            .format_short(),
        "-1.2K"
    );
}

#[test]
fn adds_and_subtracts_with_aligned_exponents() {
    let a = BigNum::from_u64(1_200);
    let b = BigNum::from_u64(800);
    assert_eq!((a + b).format_short(), "2.0K");
    assert_eq!((a - b).format_short(), "400");
}

#[test]
fn multiplication_keeps_huge_exponents_finite() {
    let huge = BigNum::new(1.0, 300).expect("finite input");
    let product = huge * huge;
    assert_eq!(product.exponent(), 600);
    assert!(product.to_f64().is_infinite());
}

#[test]
fn compares_values_across_exponents() {
    let million = BigNum::from_u64(1_000_000);
    let same = BigNum::from_u64(1_000) * BigNum::from_u64(1_000);
    assert_eq!(million, same);
    assert!(BigNum::from_u64(999) < million);
    assert!(BigNum::from_u64(1) > BigNum::new(-1.0, 3).expect("finite input"));
}

#[test]
fn division_rejects_zero_divisor() {
    let quotient = BigNum::from_u64(10)
        .checked_div(&BigNum::from_u64(4))
        .expect("divisor is non-zero");
    assert_eq!(quotient.to_f64(), 2.5);
    assert_eq!(
        BigNum::from_u64(1).checked_div(&BigNum::ZERO),
        Err(CoreError::DivisionByZero)
    );
}

#[test]
fn powi_handles_positive_zero_and_negative_exponents() {
    let two = BigNum::from_u64(2);
    assert!((two.powi(10).expect("finite result").to_f64() - 1024.0).abs() < 1e-9);
    assert_eq!(two.powi(0).expect("finite result"), BigNum::one());
    assert_eq!(two.powi(-1).expect("finite result").to_f64(), 0.5);
}

#[test]
fn parses_plain_and_scientific_text() {
    assert_eq!(BigNum::parse("1234").expect("valid").exponent(), 3);
    assert_eq!(BigNum::parse("1.5e6").expect("valid").to_f64(), 1_500_000.0);
    assert_eq!(BigNum::parse("-2e-3").expect("valid").mantissa(), -2.0);
    assert!(matches!(
        BigNum::parse("abc"),
        Err(CoreError::InvalidNumber(_))
    ));
    assert!(matches!(
        BigNum::parse(""),
        Err(CoreError::InvalidNumber(_))
    ));
}

#[test]
fn storage_string_round_trips() {
    let value = BigNum::new(1.2345, 42).expect("finite input");
    let stored = value.to_storage_string();
    assert_eq!(BigNum::parse(&stored).expect("valid storage"), value);
}

#[test]
fn display_uses_the_short_format() {
    assert_eq!(format!("{}", BigNum::from_u64(1_200)), "1.2K");
}

#[test]
fn zero_times_anything_is_zero() {
    assert_eq!(BigNum::ZERO * BigNum::from_u64(999), BigNum::ZERO);
}

#[test]
fn small_exponents_use_plain_decimals() {
    assert_eq!(
        BigNum::from_f64(12.34)
            .expect("finite input")
            .format_short(),
        "12.3"
    );
}

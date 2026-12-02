//! Integration tests for the `math` module.

use dp_core::math::{clamp01, lerp, smoothstep, Vec2};

#[test]
fn vec2_supports_basic_arithmetic() {
    let a = Vec2::new(1.0, 2.0);
    let b = Vec2::new(3.0, 5.0);
    assert_eq!(a + b, Vec2::new(4.0, 7.0));
    assert_eq!(b - a, Vec2::new(2.0, 3.0));
    assert_eq!(a * 2.0, Vec2::new(2.0, 4.0));
    assert_eq!(-a, Vec2::new(-1.0, -2.0));
}

#[test]
fn vec2_length_and_normalization() {
    let v = Vec2::new(3.0, 4.0);
    assert_eq!(v.length(), 5.0);
    assert_eq!(v.length_squared(), 25.0);
    let unit = v.normalized();
    assert!((unit.length() - 1.0).abs() < 1e-6);
    assert_eq!(Vec2::ZERO.normalized(), Vec2::ZERO);
}

#[test]
fn vec2_dot_and_distance() {
    let a = Vec2::new(1.0, 2.0);
    let b = Vec2::new(4.0, 6.0);
    assert_eq!(a.dot(b), 16.0);
    assert_eq!(a.distance(b), 5.0);
}

#[test]
fn lerp_interpolates_between_endpoints() {
    assert_eq!(lerp(0.0, 10.0, 0.25), 2.5);
    assert_eq!(lerp(-4.0, 4.0, 0.5), 0.0);
}

#[test]
fn clamp01_limits_to_unit_interval() {
    assert_eq!(clamp01(-1.0), 0.0);
    assert_eq!(clamp01(0.4), 0.4);
    assert_eq!(clamp01(2.0), 1.0);
}

#[test]
fn smoothstep_eases_in_and_out() {
    assert_eq!(smoothstep(0.0, 1.0, -1.0), 0.0);
    assert_eq!(smoothstep(0.0, 1.0, 0.5), 0.5);
    assert_eq!(smoothstep(0.0, 1.0, 2.0), 1.0);
}

#[test]
fn smoothstep_with_equal_edges_is_step_function() {
    assert_eq!(smoothstep(1.0, 1.0, 0.5), 0.0);
    assert_eq!(smoothstep(1.0, 1.0, 1.5), 1.0);
}

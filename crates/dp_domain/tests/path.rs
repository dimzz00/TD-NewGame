//! Tests for the path polyline.

use dp_core::math::Vec2;
use dp_domain::path::Path;

#[test]
fn straight_path_reports_length_and_samples() {
    let path = Path::new(vec![Vec2::new(0.0, 0.0), Vec2::new(5.0, 0.0)]).expect("valid path");
    assert_eq!(path.length(), 5.0);
    assert_eq!(path.sample(0.0), Vec2::new(0.0, 0.0));
    assert_eq!(path.sample(2.5), Vec2::new(2.5, 0.0));
    assert_eq!(path.sample(99.0), Vec2::new(5.0, 0.0));
    assert_eq!(path.sample(-1.0), Vec2::new(0.0, 0.0));
}

#[test]
fn corners_are_followed_in_order() {
    let path = Path::new(vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(0.0, 3.0),
        Vec2::new(4.0, 3.0),
    ])
    .expect("valid path");

    assert_eq!(path.length(), 7.0);
    assert_eq!(path.sample(3.0), Vec2::new(0.0, 3.0));
    assert_eq!(path.sample(5.0), Vec2::new(2.0, 3.0));
}

#[test]
fn short_paths_are_rejected() {
    assert!(Path::new(vec![]).is_err());
    assert!(Path::new(vec![Vec2::new(1.0, 1.0)]).is_err());
}

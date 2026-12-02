//! Integration tests for the `grid` module.

use dp_core::grid::{Grid, GridPos};

fn open_map() -> Grid<bool> {
    Grid::from_fn(5, 5, |_| true)
}

#[test]
fn grid_reads_writes_and_bounds_checks() {
    let mut grid = Grid::from_fn(3, 2, |pos| pos.x + pos.y);
    assert_eq!(grid.width(), 3);
    assert_eq!(grid.height(), 2);
    assert_eq!(grid.get(GridPos::new(1, 1)), Some(&2));
    assert_eq!(grid.get(GridPos::new(3, 0)), None);

    assert!(grid.set(GridPos::new(0, 0), 10));
    assert_eq!(grid.get(GridPos::new(0, 0)), Some(&10));
    assert!(!grid.set(GridPos::new(9, 9), 1));
}

#[test]
fn neighbours_stay_inside_the_grid() {
    let grid = open_map();
    assert_eq!(grid.neighbors(GridPos::new(0, 0)).count(), 2);
    assert_eq!(grid.neighbors(GridPos::new(4, 4)).count(), 2);
    assert_eq!(grid.neighbors(GridPos::new(2, 2)).count(), 4);
}

#[test]
fn pathfinding_walks_a_straight_line() {
    let grid = open_map();
    let path = grid
        .find_path(GridPos::new(0, 0), GridPos::new(3, 0), |open| *open)
        .expect("path exists");

    assert_eq!(path.first(), Some(&GridPos::new(0, 0)));
    assert_eq!(path.last(), Some(&GridPos::new(3, 0)));
    assert_eq!(path.len(), 4);
}

#[test]
fn pathfinding_routes_around_walls() {
    let mut grid = Grid::from_fn(5, 5, |_| true);
    for y in 0..4 {
        grid.set(GridPos::new(2, y), false);
    }

    let path = grid
        .find_path(GridPos::new(0, 0), GridPos::new(4, 0), |open| *open)
        .expect("path exists");

    assert!(path.contains(&GridPos::new(2, 4)));
    assert_eq!(path.last(), Some(&GridPos::new(4, 0)));
}

#[test]
fn pathfinding_returns_none_when_walled_off() {
    let mut grid = Grid::from_fn(3, 3, |_| true);
    for y in 0..3 {
        grid.set(GridPos::new(1, y), false);
    }

    assert!(grid
        .find_path(GridPos::new(0, 0), GridPos::new(2, 0), |open| *open)
        .is_none());
}

#[test]
fn pathfinding_accepts_identical_endpoints() {
    let grid = open_map();
    let path = grid
        .find_path(GridPos::new(2, 2), GridPos::new(2, 2), |open| *open)
        .expect("path exists");
    assert_eq!(path, vec![GridPos::new(2, 2)]);
}

#[test]
fn pathfinding_rejects_out_of_bounds_or_blocked_endpoints() {
    let mut grid = open_map();
    grid.set(GridPos::new(1, 1), false);

    assert!(grid
        .find_path(GridPos::new(0, 0), GridPos::new(9, 9), |open| *open)
        .is_none());
    assert!(grid
        .find_path(GridPos::new(0, 0), GridPos::new(1, 1), |open| *open)
        .is_none());
    assert!(grid
        .find_path(GridPos::new(1, 1), GridPos::new(4, 4), |open| *open)
        .is_none());
}

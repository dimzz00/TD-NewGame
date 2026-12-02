//! Grid storage and deterministic 4-direction A* pathfinding.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Neighbour order used by pathfinding: up, right, down, left.
const NEIGHBOUR_OFFSETS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// Integer cell coordinate. `x` grows right, `y` grows down.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GridPos {
    /// Column index.
    pub x: i32,
    /// Row index.
    pub y: i32,
}

impl GridPos {
    /// Creates a coordinate.
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Rectangular grid of cells.
#[derive(Debug, Clone)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    cells: Vec<T>,
}

impl<T> Grid<T> {
    /// Creates a grid by calling `fill` for every cell.
    pub fn from_fn(width: usize, height: usize, mut fill: impl FnMut(GridPos) -> T) -> Self {
        let mut cells = Vec::with_capacity(width * height);
        for y in 0..height {
            for x in 0..width {
                cells.push(fill(GridPos::new(x as i32, y as i32)));
            }
        }
        Self {
            width,
            height,
            cells,
        }
    }

    /// Grid width in cells.
    pub fn width(&self) -> usize {
        self.width
    }

    /// Grid height in cells.
    pub fn height(&self) -> usize {
        self.height
    }

    /// Whether a coordinate lies inside the grid.
    pub fn in_bounds(&self, pos: GridPos) -> bool {
        pos.x >= 0 && pos.y >= 0 && (pos.x as usize) < self.width && (pos.y as usize) < self.height
    }

    /// Borrows a cell.
    pub fn get(&self, pos: GridPos) -> Option<&T> {
        let index = self.index(pos)?;
        self.cells.get(index)
    }

    /// Mutably borrows a cell.
    pub fn get_mut(&mut self, pos: GridPos) -> Option<&mut T> {
        let index = self.index(pos)?;
        self.cells.get_mut(index)
    }

    /// Writes a cell, returning `false` when the coordinate is outside.
    pub fn set(&mut self, pos: GridPos, value: T) -> bool {
        match self.index(pos) {
            Some(index) => {
                self.cells[index] = value;
                true
            }
            None => false,
        }
    }

    /// The up to four orthogonal neighbours, in a stable order.
    pub fn neighbors(&self, pos: GridPos) -> impl Iterator<Item = GridPos> + '_ {
        NEIGHBOUR_OFFSETS.iter().filter_map(move |(dx, dy)| {
            let next = GridPos::new(pos.x + dx, pos.y + dy);
            self.in_bounds(next).then_some(next)
        })
    }

    /// Shortest 4-direction path from `start` to `goal`, inclusive.
    ///
    /// Returns `None` when an endpoint is blocked or no route exists. Ties are
    /// broken deterministically so replays stay identical.
    pub fn find_path(
        &self,
        start: GridPos,
        goal: GridPos,
        is_walkable: impl Fn(&T) -> bool,
    ) -> Option<Vec<GridPos>> {
        if !self.in_bounds(start) || !self.in_bounds(goal) {
            return None;
        }
        if !is_walkable(self.get(start)?) || !is_walkable(self.get(goal)?) {
            return None;
        }
        if start == goal {
            return Some(vec![start]);
        }

        let cell_count = self.width * self.height;
        let mut g_score = vec![u32::MAX; cell_count];
        let mut came_from: Vec<Option<GridPos>> = vec![None; cell_count];
        let mut open = BinaryHeap::new();
        let mut insertion = 0_usize;

        let start_index = self.index(start)?;
        g_score[start_index] = 0;
        open.push(Reverse((heuristic(start, goal), insertion, start)));

        while let Some(Reverse((_, _, current))) = open.pop() {
            if current == goal {
                return Some(self.reconstruct(&came_from, start, goal));
            }

            let current_index = self.index(current)?;
            let current_cost = g_score[current_index];

            for next in self.neighbors(current) {
                if !is_walkable(self.get(next)?) {
                    continue;
                }
                let next_index = self.index(next)?;
                let tentative = current_cost.saturating_add(1);
                if tentative < g_score[next_index] {
                    g_score[next_index] = tentative;
                    came_from[next_index] = Some(current);
                    insertion += 1;
                    open.push(Reverse((
                        tentative + heuristic(next, goal),
                        insertion,
                        next,
                    )));
                }
            }
        }

        None
    }

    fn reconstruct(
        &self,
        came_from: &[Option<GridPos>],
        start: GridPos,
        goal: GridPos,
    ) -> Vec<GridPos> {
        let mut path = vec![goal];
        let mut current = goal;

        while current != start {
            let previous = self.index(current).and_then(|index| came_from[index]);
            match previous {
                Some(position) => {
                    path.push(position);
                    current = position;
                }
                None => break,
            }
        }

        path.reverse();
        path
    }

    fn index(&self, pos: GridPos) -> Option<usize> {
        if !self.in_bounds(pos) {
            return None;
        }
        Some(pos.y as usize * self.width + pos.x as usize)
    }
}

fn heuristic(from: GridPos, to: GridPos) -> u32 {
    (from.x - to.x).unsigned_abs() + (from.y - to.y).unsigned_abs()
}

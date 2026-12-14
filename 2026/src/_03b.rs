use crate::_03a;
use std::cmp;
use std::iter::Iterator;

use std::ops::Add;

pub fn solve(input: &str) -> i64 {
    let trees = _03a::parse_input(input);
    let max_bounds = _bounding_box(trees.iter());

    let mut squares = Vec::<Shape>::new();
    for tree_a in trees.iter() {
        // Using `tree_a` as the origin, test every `tree_b` in the bottom right
        // quandrant. Include the x-axis (dy=0) to match non-rotated squares, but
        // exclude the y-axis (dx=0) to avoid double-counting those same non-rotated
        // squares.
        for y in tree_a.y()..=max_bounds.bottom() {
            for x in tree_a.x() + 1..=max_bounds.right() {
                let tree_b = _03a::Coord::new(x, y);
                if !trees.contains(&tree_b) {
                    continue;
                }

                let delta_0 = &tree_b - tree_a;

                let delta_90 = delta_0.rotated_clockwise_90();
                let tree_c = &tree_b + &delta_90;
                if !trees.contains(&tree_c) {
                    continue;
                }

                let delta_180 = delta_90.rotated_clockwise_90();
                let tree_d = &tree_c + &delta_180;
                if !trees.contains(&tree_d) {
                    continue;
                }

                let square = Shape::from([tree_a.clone(), tree_b, tree_c, tree_d]);
                squares.push(square);
            }
        }
    }

    return squares.len() as i64;
}

fn _bounding_box<'a>(points: impl Iterator<Item = &'a _03a::Coord>) -> _03a::Rect {
    let mut top = i32::MAX;
    let mut bottom = 0;
    let mut left = i32::MAX;
    let mut right = 0;

    for p in points {
        top = cmp::min(top, p.y());
        bottom = cmp::max(bottom, p.y());
        left = cmp::min(left, p.x());
        right = cmp::max(right, p.x());
    }

    return _03a::Rect::new(
        &_03a::Coord::new(left, top),
        &_03a::Coord::new(right, bottom),
    );
}

#[derive(Debug)]
struct Shape {
    points: Vec<_03a::Coord>,
}

impl Shape {
    fn from<const N: usize>(points: [_03a::Coord; N]) -> Shape {
        return Shape {
            points: Vec::from(points),
        };
    }
}

impl _03a::Coord {
    fn rotated_clockwise_90(&self) -> _03a::Coord {
        return _03a::Coord::new(-self.y(), self.x());
    }
}

impl Add for &_03a::Coord {
    type Output = _03a::Coord;

    fn add(self, other: Self) -> Self::Output {
        return _03a::Coord::new(self.x() + other.x(), self.y() + other.y());
    }
}

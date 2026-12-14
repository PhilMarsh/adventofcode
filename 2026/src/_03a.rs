use std::cmp;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::ops::Sub;

const TREE: char = '#';

pub fn solve(input: &str) -> i64 {
    let trees = parse_input(input);

    let mut rects = HashSet::<Rect>::new();
    for tree_a in trees.iter() {
        for tree_b in trees.iter() {
            let rect = Rect::new(tree_a, tree_b);
            if rect.is_square()
                && rect.area() > 0
                && trees.contains(&rect.top_left())
                && trees.contains(&rect.top_right())
                && trees.contains(&rect.bottom_left())
                && trees.contains(&rect.bottom_right())
            {
                rects.insert(rect);
            }
        }
    }

    return rects.len() as i64;
}

pub fn parse_input(input: &str) -> HashSet<Coord> {
    let mut parsed = HashSet::new();
    for (y, line) in input.lines().enumerate() {
        for (x, character) in line.chars().enumerate() {
            if character == TREE {
                parsed.insert(Coord {
                    x: x as i32,
                    y: y as i32,
                });
            }
        }
    }
    return parsed;
}

#[derive(Eq, PartialEq, Hash, Clone, Debug)]
pub struct Coord {
    x: i32,
    y: i32,
}

impl Coord {
    pub fn new(x: i32, y: i32) -> Coord {
        return Coord { x: x, y: y };
    }

    pub fn x(&self) -> i32 {
        return self.x;
    }

    pub fn y(&self) -> i32 {
        return self.y;
    }
}

impl Sub for &Coord {
    type Output = Coord;

    fn sub(self, other: Self) -> Coord {
        return Coord {
            x: self.x - other.x,
            y: self.y - other.y,
        };
    }
}

#[derive(Eq, Debug)]
pub struct Rect {
    a: Coord,
    b: Coord,
}

impl Rect {
    pub fn new(a: &Coord, b: &Coord) -> Rect {
        return Rect {
            a: a.clone(),
            b: b.clone(),
        };
    }

    fn top(&self) -> i32 {
        return cmp::min(self.a.y, self.b.y);
    }

    pub fn bottom(&self) -> i32 {
        return cmp::max(self.a.y, self.b.y);
    }

    fn left(&self) -> i32 {
        return cmp::min(self.a.x, self.b.x);
    }

    pub fn right(&self) -> i32 {
        return cmp::max(self.a.x, self.b.x);
    }

    fn width(&self) -> i32 {
        return self.right() - self.left();
    }

    fn height(&self) -> i32 {
        return self.bottom() - self.top();
    }

    fn area(&self) -> i32 {
        return self.width() * self.height();
    }

    fn is_square(&self) -> bool {
        return self.width() == self.height();
    }

    fn top_left(&self) -> Coord {
        return Coord {
            x: self.left(),
            y: self.top(),
        };
    }

    fn top_right(&self) -> Coord {
        return Coord {
            x: self.right(),
            y: self.top(),
        };
    }

    fn bottom_left(&self) -> Coord {
        return Coord {
            x: self.left(),
            y: self.bottom(),
        };
    }

    fn bottom_right(&self) -> Coord {
        return Coord {
            x: self.right(),
            y: self.bottom(),
        };
    }
}

impl PartialEq for Rect {
    fn eq(&self, other: &Self) -> bool {
        return self.top() == other.top()
            && self.bottom() == other.bottom()
            && self.left() == other.left()
            && self.right() == other.right();
    }
}

impl Hash for Rect {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.top().hash(state);
        self.bottom().hash(state);
        self.left().hash(state);
        self.right().hash(state);
    }
}

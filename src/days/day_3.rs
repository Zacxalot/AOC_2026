use std::{collections::HashSet, fmt::Display, fs, slice::Iter, time::Instant};

use crate::Answer;

#[derive(PartialEq, Eq, Hash, Clone, Debug)]
struct Position {
    x: usize,
    y: usize,
}

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

struct CheckTriplet(Position, Position, Position);

impl Display for CheckTriplet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}),({}),({})", self.0, self.1, self.2)
    }
}

impl CheckTriplet {
    fn from_position_and_size(position: Position, size: usize) -> CheckTriplet {
        CheckTriplet(
            Position {
                x: position.x,
                y: position.y + size,
            },
            Position {
                x: position.x + size,
                y: position.y,
            },
            Position {
                x: position.x + size,
                y: position.y + size,
            },
        )
    }
}

fn get_checks(top_left: &Position, max_width: usize) -> Vec<CheckTriplet> {
    if &top_left.x == &(max_width - 1) || &top_left.y == &(max_width - 1) {
        return vec![];
    } else {
        let checks = 1..(max_width - top_left.x);
        checks
            .map(|size| CheckTriplet::from_position_and_size(top_left.clone(), size))
            .collect()
    }
}

fn count_squares(position: &Position, trees: &HashSet<Position>, max_width: usize) -> usize {
    get_checks(position, max_width)
        .iter()
        .fold(0, |count, check| {
            if trees.contains(&check.0) && trees.contains(&check.1) && trees.contains(&check.2) {
                count + 1
            } else {
                count
            }
        })
}

#[allow(dead_code)]
pub fn execute() -> Answer {
    let time_before = Instant::now();
    let file = fs::read_to_string("./input/day_3.txt").unwrap();

    let mut trees: HashSet<Position> = HashSet::new();

    let lines = file.lines();

    let max_width = lines.clone().next().expect("No first line?").len();

    lines.enumerate().for_each(|(y, row)| {
        row.chars().enumerate().for_each(|(x, c)| {
            if c == '#' {
                trees.insert(Position { x, y });
            }
        })
    });

    let squares_count: usize = trees
        .iter()
        .map(|tree_position| count_squares(tree_position, &trees, max_width))
        .sum();

    // Code goes here!

    let part_1 = squares_count;

    let part_2 = "Part 2".to_owned();

    let duration = Instant::now() - time_before;

    Answer {
        day: 3,
        part_1: format!("{part_1}"),
        part_2,
        duration,
        no_io_duration: duration,
    }
}

#[cfg(test)]
mod tests {}

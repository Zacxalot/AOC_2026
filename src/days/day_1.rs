use std::{collections::HashMap, fs, time::Instant};

use itertools::Itertools;

use crate::Answer;

pub fn execute() -> Answer {
    let time_before = Instant::now();
    let file = fs::read_to_string("./input/day_1.txt").unwrap();
    let time_no_io = Instant::now();

    let mut counter_map: HashMap<&str, usize> = HashMap::new();

    file.lines().for_each(|v| {
        let v = counter_map.entry(v).or_insert(0);
        *v += 1;
    });

    let sorted = counter_map
        .iter()
        .sorted_by(|(_, a), (_, b)| Ord::cmp(b, a));

    let part_1 = sorted
        .clone()
        .take(3)
        .map(|(x, _)| {
            x.parse::<usize>()
                .expect("A valid number to be in the hashmap")
        })
        .fold(1, |acc, x| acc * x);

    let part_2 = sorted
        .rev()
        .take(3)
        .map(|(x, _)| {
            x.parse::<usize>()
                .expect("A valid number to be in the hashmap")
        })
        .fold(1, |acc, x| acc * x);

    let duration = Instant::now() - time_before;
    let no_io_duration = Instant::now() - time_no_io;

    Answer {
        day: 1,
        part_1: format!("{part_1}"),
        part_2: format!("{part_2}"),
        duration,
        no_io_duration,
    }
}

#[cfg(test)]
mod tests {}

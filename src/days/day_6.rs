use std::{fs, time::Instant};

use crate::{Answer, answer};

#[allow(dead_code)]
pub fn execute() -> Answer {
    let time_before = Instant::now();
    let file = fs::read_to_string("./input/day_6.txt").unwrap();
    let time_no_io = Instant::now();

    let mut part_1: u32 = 0;
    let mut part_2: u32 = 0;

    let duration = Instant::now() - time_before;
    let no_io_duration = Instant::now() - time_no_io;

    answer!(part_1, part_2, duration, no_io_duration)
}

#[cfg(test)]
mod tests {}

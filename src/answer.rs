use std::time::Duration;

use prettytable::{Row, row};

#[macro_export]
macro_rules! answer {
    ($part_1:expr, $part_2:expr, $duration:expr, $no_io_duration:expr) => {
        Answer {
            day: file!()
                .split("day_")
                .nth(1)
                .expect("day_ filename")
                .split(".rs")
                .next()
                .expect(".rs file")
                .parse::<u32>()
                .expect("numbered day"),
            part_1: format!("{}", $part_1),
            part_2: format!("{}", $part_2),
            duration: $duration,
            no_io_duration: $no_io_duration,
        }
    };
}

#[derive(Debug)]
pub struct Answer {
    pub day: u32,
    pub part_1: String,
    pub part_2: String,
    pub duration: Duration,
    pub no_io_duration: Duration,
}

impl From<Answer> for Row {
    fn from(answer: Answer) -> Row {
        row![
            &answer.day,
            &answer.part_1,
            &answer.part_2,
            &format!("{}μs", &answer.duration.as_micros()),
            &format!("{}μs", &answer.no_io_duration.as_micros())
        ]
    }
}

pub fn total_duration(answers: &[Answer]) -> (u128, u128) {
    let duration = answers
        .iter()
        .map(|x| x.duration)
        .fold(Duration::from_secs(0), |acc, x| acc + x)
        .as_micros();

    let no_io_duration = answers
        .iter()
        .map(|x| x.no_io_duration)
        .fold(Duration::from_secs(0), |acc, x| acc + x)
        .as_micros();

    (duration, no_io_duration)
}

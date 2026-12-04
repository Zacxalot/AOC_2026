use std::{collections::HashMap, fs, time::Instant};

use itertools::Itertools;

use crate::Answer;

#[derive(Clone)]
enum WaypointColour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for WaypointColour {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(WaypointColour::Red),
            'o' => Ok(WaypointColour::Orange),
            'y' => Ok(WaypointColour::Yellow),
            'g' => Ok(WaypointColour::Green),
            'b' => Ok(WaypointColour::Blue),
            'v' => Ok(WaypointColour::Violet),
            _ => Err(()),
        }
    }
}

const WAYPOINT_VARIETIES: isize = 6;

fn offset(waypoint: &WaypointColour) -> isize {
    waypoint.clone() as isize
}

fn distance(current: &WaypointColour, next: &WaypointColour) -> isize {
    match offset(next) - offset(current) {
        x if x < 0 => x + 6,
        0 => WAYPOINT_VARIETIES,
        x => x,
    }
}

struct Robot {
    pub current: WaypointColour,
    pub distance: isize,
}

impl Robot {
    fn navigate(&mut self, next: WaypointColour) {
        self.distance += distance(&self.current, &next);
        self.current = next;
    }
}

pub fn execute() -> Answer {
    let time_before = Instant::now();
    let file = fs::read_to_string("./input/day_2.txt").unwrap();
    let time_no_io = Instant::now();

    let mut robot = Robot {
        current: WaypointColour::Red,
        distance: 0,
    };

    let chars = file.chars();

    let _ = chars
        .clone()
        .map(|c| WaypointColour::try_from(c).expect("Valid colour"))
        .for_each(|waypoint| robot.navigate(waypoint));

    let part_1 = robot.distance;
    let part_2 = ((chars.count() - 5) * 6) + 25; // +5 for swaps, plus 6 for same, there's 5 total swaps (6 colours) so remove 5 and add 25 points at the end

    let duration = Instant::now() - time_before;
    let no_io_duration = Instant::now() - time_no_io;

    Answer {
        day: 2,
        part_1: format!("{part_1}"),
        part_2: format!("{part_2}"),
        duration,
        no_io_duration,
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use crate::days::day_2::{distance, offset, WaypointColour};

    #[test]
    fn colour_offsets() {
        assert_eq!(offset(&WaypointColour::Red), 0);
        assert_eq!(offset(&WaypointColour::Orange), 1);
    }

    #[test]
    fn red_to_orange() {
        assert_eq!(distance(&WaypointColour::Red, &WaypointColour::Orange), 1)
    }
}

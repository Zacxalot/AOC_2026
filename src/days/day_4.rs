use std::{collections::HashSet, fmt::Display, fs, slice::Iter, time::Instant};

use itertools::Itertools;

use crate::Answer;

#[derive(PartialEq)]
enum BarcodeDigit {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Display for BarcodeDigit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self {
            BarcodeDigit::Unknown => write!(f, "?"),
            BarcodeDigit::Red => write!(f, "r"),
            BarcodeDigit::Orange => write!(f, "o"),
            BarcodeDigit::Yellow => write!(f, "y"),
            BarcodeDigit::Green => write!(f, "g"),
            BarcodeDigit::Blue => write!(f, "b"),
            BarcodeDigit::Violet => write!(f, "v"),
        }
    }
}

impl TryFrom<char> for BarcodeDigit {
    type Error = ();

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '?' => Ok(BarcodeDigit::Unknown),
            'r' => Ok(BarcodeDigit::Red),
            'o' => Ok(BarcodeDigit::Orange),
            'y' => Ok(BarcodeDigit::Yellow),
            'g' => Ok(BarcodeDigit::Green),
            'b' => Ok(BarcodeDigit::Blue),
            'v' => Ok(BarcodeDigit::Violet),
            _ => Err(()),
        }
    }
}

struct Barcode {
    raw: Vec<BarcodeDigit>,
}

impl Barcode {
    fn required_instructions(&self) -> usize {
        if self.raw.iter().all(|v| v == &BarcodeDigit::Unknown) {
            1
        } else {
            0
        }
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            &self.raw.iter().map(|d| format!("{d}")).collect::<String>()
        )
    }
}

impl From<&str> for Barcode {
    fn from(value: &str) -> Self {
        Barcode {
            raw: value
                .chars()
                .map(|c| BarcodeDigit::try_from(c).expect("Valid digit"))
                .collect::<Vec<BarcodeDigit>>(),
        }
    }
}

#[allow(dead_code)]
pub fn execute() -> Answer {
    let time_before = Instant::now();
    let file = fs::read_to_string("./input/day_4.txt").unwrap();

    let part_1 = "a";

    let part_2 = "b";

    let duration = Instant::now() - time_before;

    Answer {
        day: 3,
        part_1: format!("{part_1}"),
        part_2: format!("{part_2}"),
        duration,
        no_io_duration: duration,
    }
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

    use crate::days::day_4::Barcode;

    #[test]
    fn all_colours() {
        let barcode_str = "?roygbv";
        let barcode = Barcode::from(barcode_str);
        assert_eq!(format!("{barcode}"), barcode_str);
    }

    #[test]
    fn all_questionmarks() {
        assert_eq!(Barcode::from("????").required_instructions(), 1);
    }
}

use std::{collections::HashSet, fmt::Display, fs, slice::Iter, time::Instant};

use itertools::Itertools;

use crate::Answer;

#[derive(PartialEq, Clone, Copy, Debug)]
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

#[derive(Clone, Debug)]
struct Barcode(Vec<BarcodeDigit>);

impl Barcode {
    fn len(&self) -> usize {
        self.0.len()
    }

    fn from_slice(slice: &[BarcodeDigit]) -> Barcode {
        Barcode(
            slice
                .iter()
                .map(|v| v.clone())
                .collect::<Vec<BarcodeDigit>>(),
        )
    }

    fn required_instructions(&self) -> usize {
        let mut window_size = 1;
        let mut pattern_match: Option<Barcode> = None;

        while pattern_match.is_none() && window_size < self.0.len() {
            let mut chunks = self.0.chunks(window_size);
            let mut running_pattern = Ok(Barcode::from_slice(chunks.next().unwrap()));

            while let Ok(pattern) = &mut running_pattern
                && let Some(chunk) = chunks.next()
            {
                running_pattern = pattern.clone().apply_slice(chunk);
            }

            if let Ok(barcode) = running_pattern {
                pattern_match = Some(barcode)
            }

            window_size += 1;
        }

        match pattern_match {
            Some(pattern) => pattern.len(),
            None => self.len(),
        }
    }

    fn apply_slice(&self, slice: &[BarcodeDigit]) -> Result<Barcode, ()> {
        Ok(Barcode(
            self.0
                .iter()
                .zip_longest(slice.iter())
                .map(|v| match v {
                    itertools::EitherOrBoth::Both(l, r) => match (l, r) {
                        (&BarcodeDigit::Unknown, _) => Ok(r.clone()),
                        (_, &BarcodeDigit::Unknown) => Ok(l.clone()),
                        _ => match l == r {
                            true => Ok(l.clone()),
                            false => Err(()),
                        },
                    },
                    itertools::EitherOrBoth::Left(l) => Ok(l.clone()),
                    itertools::EitherOrBoth::Right(r) => Ok(r.clone()),
                })
                .collect::<Result<Vec<BarcodeDigit>, ()>>()?,
        ))
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            &self.0.iter().map(|d| format!("{d}")).collect::<String>()
        )
    }
}

impl From<&str> for Barcode {
    fn from(value: &str) -> Self {
        Barcode(
            value
                .chars()
                .map(|c| BarcodeDigit::try_from(c).expect("Valid digit"))
                .collect::<Vec<BarcodeDigit>>(),
        )
    }
}

#[allow(dead_code)]
pub fn execute() -> Answer {
    let time_before = Instant::now();
    let file = fs::read_to_string("./input/day_4.txt").unwrap();
    let time_no_io = Instant::now();

    let lines = file.lines();

    let part_1 = lines
        .clone()
        .map(|v| Barcode::from(v).required_instructions())
        .sum::<usize>();

    let part_2 = Barcode::from(lines.collect::<String>().as_str()).required_instructions();

    let duration = Instant::now() - time_before;
    let no_io_duration = Instant::now() - time_no_io;

    Answer {
        day: 4,
        part_1: format!("{part_1}"),
        part_2: format!("{part_2}"),
        duration,
        no_io_duration,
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

    #[test]
    fn four() {
        assert_eq!(Barcode::from("??bg?v??").required_instructions(), 4);
    }
}

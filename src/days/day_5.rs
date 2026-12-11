use std::{collections::HashSet, fmt::Display, fs, slice::Iter, time::Instant};

use itertools::Itertools;

use crate::{Answer, answer};

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Backspace,
}

struct FancyMicrowave {
    display: usize,
}

impl FancyMicrowave {
    fn new() -> FancyMicrowave {
        FancyMicrowave { display: 0 }
    }

    fn press(&mut self, button: Button) {
        match button {
            Button::Append(v) => {
                self.display = format!("{}{v}", self.display)
                    .parse::<usize>()
                    .expect("valid usize")
            }
            Button::Multiply(v) => self.display = self.display * v,
            Button::Divide(v) => self.display = self.display / v,
            Button::Replace(b, a) => {
                self.display = self
                    .display
                    .to_string()
                    .replace(&b.to_string(), &a.to_string())
                    .parse::<usize>()
                    .expect("digits to still be digits")
            }
            Button::Oct => {
                self.display = format!("{:o}", self.display)
                    .parse::<usize>()
                    .expect("valid usize")
            }
            Button::Backspace => self.display = self.display / 10,
        }
    }
}

#[allow(dead_code)]
pub fn execute() -> Answer {
    let time_before = Instant::now();
    let file = fs::read_to_string("./input/day_5.txt").unwrap();
    let time_no_io = Instant::now();

    let part_1 = "a";
    let part_2 = "b";

    let duration = Instant::now() - time_before;
    let no_io_duration = Instant::now() - time_no_io;

    answer!(part_1, part_2, duration, no_io_duration)
}

#[cfg(test)]
mod tests {
    use super::{Button, FancyMicrowave};

    #[test]
    fn append() {
        let mut microwave = FancyMicrowave::new();
        microwave.press(Button::Append(1));
        assert_eq!(microwave.display, 1);
    }

    #[test]
    fn multiply() {
        let mut microwave = FancyMicrowave::new();
        microwave.press(Button::Append(1));
        microwave.press(Button::Multiply(5));
        assert_eq!(microwave.display, 5);
    }

    #[test]
    fn divide() {
        let mut microwave = FancyMicrowave::new();
        microwave.press(Button::Append(1));
        microwave.press(Button::Multiply(118));
        microwave.press(Button::Divide(7));
        assert_eq!(microwave.display, 16);
    }

    #[test]
    fn replace() {
        let mut microwave = FancyMicrowave::new();
        microwave.press(Button::Append(1));
        microwave.press(Button::Append(2));
        microwave.press(Button::Append(3));
        microwave.press(Button::Replace(2, 4));
        assert_eq!(microwave.display, 143);
    }

    #[test]
    fn oct() {
        let mut microwave = FancyMicrowave::new();
        microwave.press(Button::Append(1));
        microwave.press(Button::Append(2));
        microwave.press(Button::Append(3));
        microwave.press(Button::Oct);
        assert_eq!(microwave.display, 173);
    }

    #[test]
    fn backspace() {
        let mut microwave = FancyMicrowave::new();
        microwave.press(Button::Append(1));
        microwave.press(Button::Append(2));
        microwave.press(Button::Append(3));
        microwave.press(Button::Backspace);
        assert_eq!(microwave.display, 12);
    }
}

use std::{
    collections::HashSet,
    fmt::{Display, Formatter},
    fs,
    slice::Iter,
    sync::LazyLock,
    time::Instant,
};

use itertools::Itertools;
use regex::Regex;

use crate::{Answer, answer};

#[derive(Debug)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Oct,
    Backspace,
}

impl TryFrom<&str> for Button {
    type Error = ();

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut chars = value.chars();

        match chars.next() {
            Some('o') => Ok(Button::Oct),
            Some('b') => Ok(Button::Backspace),
            Some('*') => Ok(Button::Multiply(
                chars.next().ok_or(())?.to_digit(10).ok_or(())?,
            )),
            Some('/') => Ok(Button::Divide(
                chars.next().ok_or(())?.to_digit(10).ok_or(())?,
            )),
            Some(l) => match chars.next() {
                None => Ok(Button::Append(l.to_digit(10).ok_or(())?)),
                Some('-') => Ok(Button::Replace(
                    l.to_digit(10).ok_or(())?,
                    chars.skip(1).next().ok_or(())?.to_digit(10).ok_or(())?,
                )),
                _ => Err(()),
            },
            None => Err(()),
        }
    }
}

struct FancyMicrowaveDisplay(u32);

impl FancyMicrowaveDisplay {
    fn reset(&mut self) {
        self.0 = 0
    }

    fn set(&mut self, set: u32) {
        self.0 = set
    }

    fn press(&mut self, button: &Button) {
        match button {
            Button::Append(v) => {
                self.0 = format!("{}{v}", self.0).parse::<u32>().expect("valid u32")
            }
            Button::Multiply(v) => self.0 = self.0 * v,
            Button::Divide(v) => self.0 = self.0 / v,
            Button::Replace(b, a) => {
                self.0 = self
                    .to_string()
                    .replace(&b.to_string(), &a.to_string())
                    .parse::<u32>()
                    .expect("digits to still be digits")
            }
            Button::Oct => self.0 = format!("{:o}", self.0).parse::<u32>().expect("valid u32"),
            Button::Backspace => self.0 = self.0 / 10,
        }
    }
}

impl Display for FancyMicrowaveDisplay {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

struct FancyMicrowave {
    display: FancyMicrowaveDisplay,
    numbers_reached: HashSet<u32>,
    buttons: Vec<Button>,
}

impl FancyMicrowave {
    fn new(button_string: &str) -> FancyMicrowave {
        let buttons = CAPTURE_BUTTON_OPTIONS
            .captures_iter(&button_string)
            .map(|matching| matching.extract::<1>().1[0])
            .map(|v| Button::try_from(v).expect("valid button"))
            .collect::<Vec<Button>>();

        let mut numbers_reached = HashSet::new();

        numbers_reached.insert(0);

        FancyMicrowave {
            display: FancyMicrowaveDisplay(0),
            numbers_reached,
            buttons,
        }
    }
}

static CAPTURE_BUTTON_OPTIONS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\[(\S*)\]").expect("I know my regex is fine baby"));

#[allow(dead_code)]
pub fn execute() -> Answer {
    let time_before = Instant::now();
    let file = fs::read_to_string("./input/day_5.txt").unwrap();
    let time_no_io = Instant::now();

    let mut microwave = FancyMicrowave::new(&file);

    println!("{:?}", microwave.buttons);

    let mut part_1: u32 = 0;
    let mut end_found = false;
    let mut i = 0;

    while end_found == false {
        i += 1;

        let mut new_numbers_reached: HashSet<u32> = HashSet::new();
        microwave.numbers_reached.clone().iter().for_each(|v| {
            new_numbers_reached.insert(*v);
            microwave.buttons.iter().for_each(|button| {
                microwave.display.set(*v);

                microwave.display.press(button);

                if microwave.display.0.to_string().len() <= 4 {
                    new_numbers_reached.insert(microwave.display.0);
                }
            });
        });

        if new_numbers_reached == microwave.numbers_reached {
            end_found = true
        } else {
            microwave.numbers_reached = new_numbers_reached;

            if i == 3 {
                part_1 = microwave.numbers_reached.iter().sum::<u32>();
            }
        }
    }

    let part_2 = microwave.numbers_reached.iter().sum::<u32>();

    let duration = Instant::now() - time_before;
    let no_io_duration = Instant::now() - time_no_io;

    answer!(part_1, part_2, duration, no_io_duration)
}

#[cfg(test)]
mod tests {
    use super::{Button, FancyMicrowave};

    #[test]
    fn append() {
        let mut microwave = FancyMicrowave::new("");
        microwave.display.press(&Button::Append(1));
        assert_eq!(microwave.display.0, 1);
    }

    #[test]
    fn multiply() {
        let mut microwave = FancyMicrowave::new("");
        microwave.display.press(&Button::Append(1));
        microwave.display.press(&Button::Multiply(5));
        assert_eq!(microwave.display.0, 5);
    }

    #[test]
    fn divide() {
        let mut microwave = FancyMicrowave::new("");
        microwave.display.press(&Button::Append(1));
        microwave.display.press(&Button::Multiply(118));
        microwave.display.press(&Button::Divide(7));
        assert_eq!(microwave.display.0, 16);
    }

    #[test]
    fn replace() {
        let mut microwave = FancyMicrowave::new("");
        microwave.display.press(&Button::Append(1));
        microwave.display.press(&Button::Append(2));
        microwave.display.press(&Button::Append(3));
        microwave.display.press(&Button::Replace(2, 4));
        assert_eq!(microwave.display.0, 143);
    }

    #[test]
    fn oct() {
        let mut microwave = FancyMicrowave::new("");
        microwave.display.press(&Button::Append(1));
        microwave.display.press(&Button::Append(2));
        microwave.display.press(&Button::Append(3));
        microwave.display.press(&Button::Oct);
        assert_eq!(microwave.display.0, 173);
    }

    #[test]
    fn backspace() {
        let mut microwave = FancyMicrowave::new("");
        microwave.display.press(&Button::Append(1));
        microwave.display.press(&Button::Append(2));
        microwave.display.press(&Button::Append(3));
        microwave.display.press(&Button::Backspace);
        assert_eq!(microwave.display.0, 12);
    }
}

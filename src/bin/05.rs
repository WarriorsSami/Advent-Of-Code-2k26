use crate::Button::{Append, Bksp, DivFloor, Mul, Oct, Replace};
use std::collections::{HashSet, VecDeque};
use std::iter::Peekable;
use std::str::Chars;

advent_of_code::solution!(5);

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
enum Button {
    Append(u64),
    Mul(u64),
    DivFloor(u64),
    Replace { a: u64, b: u64 },
    Oct,
    Bksp,
}

impl Button {
    pub fn parse(line: &str) -> Option<Self> {
        let mut chars = line.chars().peekable();

        if *chars.peek()? != '[' {
            return None;
        }
        chars.next();

        if *chars.peek()? == '*' {
            chars.next();
            let op = Mul(Self::read_number(&mut chars));
            return Some(op);
        }

        if *chars.peek()? == '/' {
            chars.next();
            let op = DivFloor(Self::read_number(&mut chars));
            return Some(op);
        }

        if *chars.peek()? == 'o' {
            return Some(Oct);
        }

        if *chars.peek()? == 'b' {
            return Some(Bksp);
        }

        let a = Self::read_number(&mut chars);
        if *chars.peek()? == ']' {
            chars.next();
            let op = Append(a);
            return Some(op);
        }

        if chars.next()? == '-' && chars.next()? == '>' {
            let b = Self::read_number(&mut chars);
            let op = Replace { a, b };
            return Some(op);
        }

        None
    }

    fn read_number(chars: &mut Peekable<Chars>) -> u64 {
        let mut number = 0u64;
        while let Some(digit) = chars.peek()
            && let Some(digit) = digit.to_digit(10)
        {
            number *= 10;
            number += digit as u64;
            chars.next();
        }

        number
    }

    pub fn press(&self, mut seed: u64) -> u64 {
        match self {
            Append(a) => {
                let mut mask = 1u64;
                let mut number = *a;
                while number != 0 {
                    number /= 10;
                    mask *= 10;
                }

                seed * mask + a
            }
            Mul(a) => seed * *a,
            DivFloor(a) => seed / *a,
            Replace { a, b } => {
                if seed == 0 && *a == 0 {
                    return *b;
                }

                let mut mask = 1u64;
                let mut number = 0u64;
                while seed != 0 {
                    let digit = if seed % 10 == *a { *b } else { seed % 10 };
                    seed /= 10;
                    number += digit * mask;
                    mask *= 10;
                }

                number
            }
            Oct => {
                let mut mask = 1u64;
                let mut number = 0u64;
                while seed != 0 {
                    let digit = seed % 8;
                    seed /= 8;
                    number += digit * mask;
                    mask *= 10;
                }

                number
            }
            Bksp => seed / 10,
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let ops = input
        .split(' ')
        .filter_map(|op| Button::parse(op))
        .collect::<Vec<Button>>();

    let mut q = VecDeque::new();
    let mut seen = HashSet::new();

    for op in &ops {
        q.push_back((0u64, op, 0u8));
    }

    while let Some((seed, button, press_cnt)) = q.pop_front() {
        seen.insert(seed);

        // prune here
        if press_cnt >= 3 {
            continue;
        }

        let number = button.press(seed);
        for op in &ops {
            q.push_back((number, op, press_cnt + 1));
        }
    }

    let sum = seen.iter().sum::<u64>();

    Some(sum)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ops = input
        .split(' ')
        .filter_map(|op| Button::parse(op))
        .collect::<Vec<Button>>();

    let mut q = VecDeque::new();
    let mut numbers = HashSet::new();
    let mut seen = HashSet::new();

    for op in &ops {
        q.push_back((0u64, op));
    }

    while let Some((seed, button)) = q.pop_front() {
        // prune here
        if seed >= 10000 || seen.contains(&(seed, button)) {
            continue;
        }

        numbers.insert(seed);
        seen.insert((seed, button));
        let number = button.press(seed);
        for op in &ops {
            q.push_back((number, op));
        }
    }

    let sum = numbers.iter().sum::<u64>();

    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}

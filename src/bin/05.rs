use std::{collections::{HashSet, VecDeque}, iter::repeat_n};
use itertools::Itertools;

advent_of_code::solution!(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Append(usize),
    Multiply(usize),
    Division(usize),
    Replace(usize, usize),
    Octal,
    Backspace
}

trait Digits {
    fn len(&self) -> usize;
}

impl Digits for usize {
    fn len(&self) -> usize {
        self.checked_ilog10().unwrap_or(0) as usize + 1
    }
}

impl Button {
    fn new(input: &str) -> Self {
        let input = input.strip_circumfix('[', ']').unwrap().as_bytes();
        let digit = |i: usize| (input[i] - b'0') as usize;
        match input[0] {
            b'*' => Self::Multiply(digit(1)),
            b'/' => Self::Division(digit(1)),
            b'0'..=b'9' if input.len() == 1 => Self::Append(digit(0)),
            b'o' => Self::Octal,
            b'b' => Self::Backspace,
            _ => Self::Replace(digit(0), digit(3))
        }
    }

    fn push(self, state: usize) -> usize {
        match self {
            Self::Multiply(mul) => state * mul,
            Self::Division(div) => state / div,
            Self::Append(append) => (state * 10) + append,
            Self::Octal => {
                let mut octal: usize = 0;
                let mut place = 1;
                let mut state = state;
                while state > 0 {
                    octal += (state % 8) * place;
                    state >>= 3;
                    place *= 10;
                }
                octal
            },
            Self::Backspace => state / 10,
            Self::Replace(from, to) => {
                let digits = state.len();
                let mut replaced = 0;
                for idx in 0..digits {
                    let mut digit = (state / 10usize.pow(idx as u32)) % 10;
                    if digit == from { digit = to }
                    replaced += digit * 10usize.pow(idx as u32)
                }
                replaced
            }
        }
    }

    fn is_valid_first(self) -> bool {
        match self {
            Self::Append(_) => true,
            Self::Replace(0, _) => true,
            _ => false
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = input.split_ascii_whitespace().map(Button::new).collect_vec();

    // There are only a few start buttons possible (append and replace 0->x)
    // So for max 3 presses we need the permutations of 0, 1 and 2 additional
    // presses and then create the cartesian product with the start buttons.
    let tails = (0..=2).flat_map(|len| repeat_n(buttons.iter(), len).multi_cartesian_product());

    let outputs: HashSet<usize> = buttons
        .iter()
        .filter(|b| b.is_valid_first())
        .cartesian_product(tails)
        .map(|(start, rest)| std::iter::once(start).chain(rest))
        .map(|seq| {
            seq.fold(0, |state, button| button.push(state))
        }).collect();

    Some(outputs.iter().sum::<usize>() as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    // I guess we can do a search with a queue and seen set?
    // Start with 0, press all buttons, check if seen else queue?
    let buttons = input.split_ascii_whitespace().map(Button::new).collect_vec();
    let mut queue = VecDeque::from([0]);
    let mut seen = HashSet::from([0]);
    while let Some(state) = queue.pop_front() {
        for button in buttons.iter() {
            let output = button.push(state);
            if output < 10_000 {
                if seen.insert(output) {
                    queue.push_back(output);
                }
            }
        }
    }
    Some(seen.iter().sum::<usize>() as u64)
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

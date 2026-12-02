advent_of_code::solution!(2);
use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<u64> {
    let positions: HashMap<char, usize> = "roygbv".char_indices().map(|(k, v)| (v, k)).collect();
    let mut cur_pos: usize = 0;
    let mut distance: usize = 0;
    for next_instruction in input.chars() {
        let next_pos = positions[&next_instruction];
        distance += (next_pos + 5 - cur_pos) % 6 + 1;
        cur_pos = next_pos;
    }
    Some(distance as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let optimal = "rvbgyo".chars();
    let mut program = String::new();
    for c in optimal {
        program.extend(vec![c; input.chars().filter(|&ch| ch == c).count()].iter());
    }
    part_one(&program)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(32));
    }
}

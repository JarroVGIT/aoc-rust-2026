advent_of_code::solution!(1);

use itertools::Itertools;

pub fn part_one(input: &str) -> Option<u64> {
    let numbers: Vec<u64> = input.lines().map(|i| i.parse().unwrap()).collect();
    let counts = numbers.into_iter().counts();
    let top_three: Vec<u64>  = counts.iter().k_largest_by_key(3, |(_, v)| *v ).map(|(&k, _)| k).collect();
    Some(top_three.iter().product())
}

pub fn part_two(input: &str) -> Option<u64> {
    let numbers: Vec<u64> = input.lines().map(|i| i.parse().unwrap()).collect();
    let counts = numbers.into_iter().counts();
    let top_three: Vec<u64>  = counts.iter().k_smallest_by_key(3, |(_, v)| *v ).map(|(&k, _)| k).collect();
    Some(top_three.iter().product())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}

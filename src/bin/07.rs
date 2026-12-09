use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(7);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Position<'a> {
    Exact(usize, usize),
    Relative(isize, isize, &'a str),
    Between(&'a str, &'a str)
}

impl<'a> Position<'a> {
    fn new_with_name(input: &'a str) -> (&'a str, Position<'a>) {
        let parts = input.split_ascii_whitespace().collect_vec();
        if parts[2] == "at" {
            let x = parts[3].split_once(',').unwrap().0.parse().unwrap();
            let y = parts[3].split_once(',').unwrap().1.parse().unwrap();
            (parts[0], Self::Exact( x, y))
        } else if parts[2] == "between" {
            (parts[0], Self::Between(parts[3], parts[5]))
        } else {
            let x = parts[2].split_once(',').unwrap().0.parse().unwrap();
            let y = parts[2].split_once(',').unwrap().1.parse().unwrap();
            let to = parts[4];
            (parts[0], Self::Relative(x, y, to))
        }
    }
}
trait AsIsize {
    fn as_isize(&self) -> (isize, isize);
}

impl AsIsize for (usize, usize) {
    fn as_isize(&self) -> (isize, isize) {
        (self.0 as isize, self.1 as isize)
    }
}

fn get_coords(node: &str, coords: &HashMap<&str, Position>) -> (usize, usize) {
    match coords.get(node) {
        Some(Position::Exact(x,y )) => (*x, *y),
        Some(Position::Between(left, right)) => {
            let (lx,ly) = get_coords(left, coords);
            let (rx,ry) = get_coords(right, coords);
            let x = (lx + rx) / 2;
            let y = (ly + ry) / 2;
            (x, y)
        }
        Some(Position::Relative(dx, dy, to)) => {
            let (x,y) = get_coords(to, coords).as_isize();
            let x = (x+dx) as usize;
            let y = (y+dy) as usize;
            (x,y)
        }
        None => unimplemented!()
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let coords: HashMap<&str, Position> = input.lines().map(Position::new_with_name).collect();
    let shovel = get_coords("SHOVEL", &coords);
    Some(format!("{},{}", shovel.0, shovel.1))
}

pub fn part_two(_input: &str) -> Option<String> {
    // Yeah that's not happening.
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".to_string()));

    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

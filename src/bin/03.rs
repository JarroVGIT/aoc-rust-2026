use std::collections::HashSet;

advent_of_code::solution!(3);

fn trees(input: &str) -> (Vec<(usize, usize)>, HashSet<(usize, usize)>) {
    let mut trees_vec: Vec<(usize, usize)> = vec![];
    for (y, line) in input.lines().enumerate() {
        for (x, chr) in line.char_indices() {
            if chr == '#' { trees_vec.push((x,y)) }
        }
    }
    let trees_set: HashSet<(usize, usize)> = HashSet::from_iter(trees_vec.iter().cloned());
    (trees_vec, trees_set)
}

pub fn part_one(input: &str) -> Option<u64> {
    // Store length (y) and width (x) of the grid to use in iteration later.
    let length = input.lines().count();
    let width = input.lines().next().map_or(0, str::len);

    // Create a Vec and HashSet with all coords that have a # for in-order traversal and O(1) lookup.
    let (trees_vec, trees_set) = trees(input);

    let mut squares = 0;
    for (x,y) in trees_vec {
        let max_width = width - 1 - x;
        let max_length = length - 1 - y;
        let max_side = max_length.min(max_width);

        for add in 1..=max_side {
            if trees_set.contains(&(x+add,y)) &&
                trees_set.contains(&(x+add,y+add)) &&
                trees_set.contains(&(x,y+add)) {
                    squares += 1;
                }
        }
    }
    Some(squares as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    // Store length (y) and width (x) of the grid to use in iteration later.
    let length = input.lines().count();
    let width = input.lines().next().map_or(0, str::len);

    // Create a Vec and HashSet with all coords that have a # for in-order traversal and O(1) lookup.
    let (trees_vec, trees_set) = trees(input);

    let mut squares = 0;
    for (x,y) in trees_vec {
        let max_width = width - 1 - x;
        let max_length = length - 1 - y;

        for add_y in 0..=max_length {
            for add_x in 1..=max_width {
                let coord_up_left = (x, y);
                let coord_up_right = (coord_up_left.0+add_x, coord_up_left.1+add_y);
                let coord_down_right = (coord_up_right.0.wrapping_sub(add_y),coord_up_right.1+add_x);
                let coord_down_left = (coord_down_right.0.wrapping_sub(add_x), coord_down_right.1.wrapping_sub(add_y));
                if trees_set.contains(&coord_up_right) &&
                    trees_set.contains(&coord_down_right) &&
                    trees_set.contains(&coord_down_left) {
                        squares += 1;
                }
            }

        }
    }
    Some(squares as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two_1() {
        let result = part_two(&&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(196));
    }

    #[test]
    fn test_part_two_2() {
        let result = part_two(&&advent_of_code::template::read_file_part("examples", DAY, 2));
        assert_eq!(result, Some(5));
    }
}

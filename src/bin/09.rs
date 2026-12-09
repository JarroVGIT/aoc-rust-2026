
advent_of_code::solution!(9);

trait Neighbors {
    fn up(&self, x: usize, y: usize) -> Option<u8>;
    fn down(&self, x: usize, y: usize) -> Option<u8>;
    fn left(&self, x: usize, y: usize) -> Option<u8>;
    fn right(&self, x: usize, y: usize) -> Option<u8>;
}

impl Neighbors for Vec<Vec<u8>> {
    fn up(&self, x: usize, y: usize) -> Option<u8> {
        if y == 0 { None }
        else { Some(self[y-1][x]) }
    }

    fn down(&self, x: usize, y: usize) -> Option<u8> {
        if y >= self.len() - 1 { None }
        else { Some(self[y+1][x]) }
    }

    fn left(&self, x: usize, y: usize) -> Option<u8> {
        if x == 0 { None }
        else { Some(self[y][x-1]) }
    }

    fn right(&self, x: usize, y: usize) -> Option<u8> {
        if x >= self[0].len() - 1 { None }
        else { Some(self[y][x+1]) }
    }
}

fn to_milis(trace: u8, x: usize, y: usize) -> usize {
    let milis = match trace {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0
    };
    let position_factor = 1 + y + (x * 1000);
    milis * position_factor
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid: Vec<Vec<u8>> = input.lines().map(|l| l.as_bytes().to_vec()).collect();

    let width = grid[0].len();
    let height = grid.len();

    let mut start_y = 0;
    let mut start_x = 0;

    loop {
        let mut found = false;
        for y in 0..height {
            if y < start_y { continue; }
            if found { break; }
            for x in 0..width {
                if y == start_y && x < start_x { continue }
                if grid[y][x] != b'.' { continue }
                // Check if there is only one possible trace. If there is, this might impact
                // previous iterations, (basically from y-1 and x-1 onwards)
                let up = grid.up(x, y);
                let down = grid.down(x, y);
                let left = grid.left(x, y);
                let right = grid.right(x, y);

                // "-" is the only possible trace if
                // (negative) up and down cannot possibly connect (e.g.  down has -/F/7 or is oob AND up has -/L/J or oob)
                // OR
                // (positive) left and right must connect (e.g. left has -/F/L AND right has -/J/7)
                if (down.is_none_or(|v| [b'#', b'-', b'F', b'7'].contains(&v)) && up.is_none_or(|v| [b'#', b'-', b'L', b'J'].contains(&v))) ||
                    (left.is_some_and(|v| [b'-', b'F', b'L'].contains(&v)) && right.is_some_and(|v| [b'-', b'7', b'J'].contains(&v))) {
                        grid[y][x] = b'-';
                        found = true;
                }

                // "|" is the only possible trace if
                // (negative) left and right cannot possibly connect (e.g.  left has |/J/7 or is oob AND right has |/F/L or oob)
                // OR
                // (positive) up and down must connect (e.g. up has |/7/F AND down has |/L/J)
                if (left.is_none_or(|v| [b'#', b'|', b'J', b'7'].contains(&v)) && right.is_none_or(|v| [b'#', b'|', b'F', b'L'].contains(&v))) ||
                    (up.is_some_and(|v| [b'|', b'7', b'F'].contains(&v)) && down.is_some_and(|v| [b'|', b'L', b'J'].contains(&v))) {
                        grid[y][x] = b'|';
                        found = true;
                }

                // "L" is the only possible trace if
                // (negative) down and left cannot possibly connect (e.g.  down has -/F/7 or is oob AND left has |/J/7 or oob)
                // OR
                // (positive) up and right must connect (e.g. up has |/7/F AND right has -/J/7)
                if (down.is_none_or(|v| [b'#', b'-', b'F', b'7'].contains(&v)) && left.is_none_or(|v| [b'#', b'|', b'J', b'7'].contains(&v))) ||
                    (up.is_some_and(|v| [b'|', b'7', b'F'].contains(&v)) && right.is_some_and(|v| [b'-', b'7', b'J'].contains(&v))) {
                        grid[y][x] = b'L';
                        found = true;
                }

                // "J" is the only possible trace if
                // (negative) down and right cannot possibly connect (e.g.  down has -/F/7 or is oob AND right has |/F/L or oob)
                // OR
                // (positive) up and left must connect (e.g. up has |/7/F AND left has -/F/L)
                if (down.is_none_or(|v| [b'#', b'-', b'F', b'7'].contains(&v)) && right.is_none_or(|v| [b'#', b'|', b'F', b'L'].contains(&v))) ||
                    (up.is_some_and(|v| [b'|', b'7', b'F'].contains(&v)) && left.is_some_and(|v| [b'-', b'F', b'L'].contains(&v))) {
                        grid[y][x] = b'J';
                        found = true;
                }

                // "7" is the only possible trace if
                // (negative) up and right cannot possibly connect (e.g.  up has -/L/J or is oob AND right has |/F/L or oob)
                // OR
                // (positive) down and left must connect (e.g. down has |/L/J AND left has -/F/L)
                if (up.is_none_or(|v| [b'#', b'-', b'L', b'J'].contains(&v)) && right.is_none_or(|v| [b'#', b'|', b'F', b'L'].contains(&v))) ||
                    (down.is_some_and(|v| [b'|', b'L', b'J'].contains(&v)) && left.is_some_and(|v| [b'-', b'F', b'L'].contains(&v))) {
                        grid[y][x] = b'7';
                        found = true;
                }

                // "F" is the only possible trace if
                // (negative) up and left cannot possibly connect (e.g.  up has -/L/J or is oob AND left has |/J/7 or oob)
                // OR
                // (positive) down and right must connect (e.g. down has |/L/J AND right has -/J/7)
                if (up.is_none_or(|v| [b'#', b'-', b'L', b'J'].contains(&v)) && left.is_none_or(|v| [b'#', b'|', b'J', b'7'].contains(&v))) ||
                    (down.is_some_and(|v| [b'|', b'L', b'J'].contains(&v)) && right.is_some_and(|v| [b'-', b'7', b'J'].contains(&v))) {
                        grid[y][x] = b'F';
                        found = true;
                }

                // if we found and inserted a certain trace, we can break and restart from a bit earlier.
                if found {
                    start_y = y.saturating_sub(1);
                    start_x = x.saturating_sub(1);
                    break;
                }
            }
            if found { break }
        }
        if !found { break } // We ran through the entire thing and couldn't find any more certain traces
    }

    let milis: usize = grid.into_iter().enumerate().map(|(y, row)| {
        row.into_iter().enumerate().map(|(x, val)| to_milis(val, x, y)).sum::<usize>()
    }).sum();

    Some(milis as u64)
}

pub fn part_two(_input: &str) -> Option<u64> {
    // I think this is DFS but also keeping track of what
    // traces are impossible at a given location. For example:
    //
    //  V This can be | or F but not 7 (because it would close).
    // |...
    // LJ..
    // Any new piece added changes the "impossible" list of the
    // neighbours, making the search space smaller.
    // I am too tired to do this, and I actually want to make part 1
    // a LOT nicer; i have 6 similar if statements which I am
    // pretty sure can be folded into a single nice statement somehow.
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

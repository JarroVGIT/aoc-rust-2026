advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let mut total = 0;

    for line in input.lines() {
        let line: Vec<char> = line.chars().collect();
        'instr_len: for instr_len in 1..=line.len() {
            let mut instr: Vec<char> = line[0..instr_len].iter().copied().collect();
            for step in 1..=(line.len() / instr_len) {
                for i in 0..instr_len {
                    if i + step * instr_len >= line.len() {
                        break; // out of bounds
                    }
                    if line[i+step*instr_len] == '?' {
                        // if the char we compare against is ?, we can just continue checking.
                        continue;
                    }
                    if instr[i] == '?' {
                        // If the instruction contains a ?, then we either replace it with
                        // the ? of the compared position or the real character. The next
                        // step will check against that character then again.
                        instr[i] = line[i+step*instr_len];
                    }
                    if instr[i] != line[i+step*instr_len] {
                        // mismatch, so continue with next instr_len.
                        continue 'instr_len;
                    }
                }
            }
            // if we didn't continue 'instr_len, then we have found a length that works and we break out.
            total += instr_len;
            break;
        }
    }
    Some(total as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    part_one(&input.replace("\n", ""))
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
        let result = part_two(&advent_of_code::template::read_file_part("examples", DAY, 1));
        assert_eq!(result, Some(16));
    }
}

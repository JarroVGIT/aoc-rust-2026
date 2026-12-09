use itertools::Itertools;

advent_of_code::solution!(8);

fn password(seed: &str, start: usize, length: usize) -> String {
    // After N steps, the length of the string is seed.len() + ((N(N+1)) / 2).
    // So, if we can determine which step contains "start", we can then determine
    // where that char is coming from. Step N add n1..n2 chars, where the nx is the start char.
    // The sequence of that chars of step N comes from the seed.len()..seed.len()+N chars
    // in reverse order.

    //          |-> origin_idx
    //          |           | -> idx 1 of chunk 6, idx 21 of string.
    //          V           V
    // abcdeacbedccaedebcaecdebca
    // 01234567891111111111222222
    //           0123456789012345
    //      122333444455555666666 (added in step)
    // Goal: get origin of index 21 (d).
    // seed.len = 5
    // step = 6 -> string_len at step 6 = 26
    // origin_idx = 21

    // idx_in_step = origin_idx - (string_len - step) = 21 - (26 - 6) = 1
    // rev_idx_in_step = step - 1 - idx_in_step -> 6 - 1 -1 = 4
    // origin_idx = step + rev_idx_in_step - 1 = 9

    let mut password = String::with_capacity(length);
    for idx in (start-1)..(start-1+length) {
        let mut origin_idx = idx;
        while !(origin_idx < seed.len()) {
            // Determine original step that added this character.
            let step = (1..).find(|&n| {
                let string_len = seed.len() + (n*(n+1)/2);
                origin_idx < string_len
            }).unwrap();

            // Determine the position within the last chunk that was added in `step`
            let string_len = seed.len() + (step*(step+1)/2);
            let idx_in_step =  origin_idx - (string_len - step);
            let rev_idx_in_step = (step - 1) - idx_in_step;
            origin_idx = step + rev_idx_in_step - 1;
        }
        password.push(seed.chars().nth(origin_idx).unwrap());
    }
    password
}

pub fn part_one(input: &str) -> Option<String> {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_ascii_whitespace().collect_vec()[1];
    let start: usize = lines.next().unwrap().split_ascii_whitespace().collect_vec()[2].parse().unwrap();
    let length: usize = lines.next().unwrap().split_ascii_whitespace().collect_vec()[2].parse().unwrap();

    Some(password(seed, start, length))
}



pub fn part_two(input: &str) -> Option<String> {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().split_ascii_whitespace().collect_vec()[1];
    let start: usize = lines.next().unwrap().split_ascii_whitespace().collect_vec()[2].parse().unwrap();
    let length: usize = lines.next().unwrap().split_ascii_whitespace().collect_vec()[2].parse().unwrap();

    Some(password(seed, start+100000000000000, length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}

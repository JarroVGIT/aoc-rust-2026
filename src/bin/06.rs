use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let mut adj: HashMap<usize, Vec<usize>> = HashMap::new();
    for line in input.lines() {
        let (node, conns) = line.split_once('-').unwrap();
        let node: usize = node.parse().unwrap();
        for conn in conns.split(',') {
            let conn: usize = conn.parse().unwrap();
            adj.entry(node).or_default().push(conn);
            adj.entry(conn).or_default().push(node);
        }
    }
    let corners = adj.iter()
        .filter(|&(_, conns)| conns.len() == 2)
        .map(|(&node, _)| node)
        .collect_vec();

    let distances: Vec<HashMap<usize, usize>> = corners
        .iter()
        .map(|&corner| {
            let mut dist = HashMap::from([(corner, 0usize)]);
            let mut queue = VecDeque::from([corner]);
            while let Some(node) = queue.pop_front() {
                let steps = dist[&node];
                for &neighbor in &adj[&node] {
                    if !dist.contains_key(&neighbor) {
                        dist.insert(neighbor, steps + 1);
                        queue.push_back(neighbor);
                    }
                }
            }
            dist
        })
        .collect();

    let center = distances[0]
        .iter()
        .find(|&(node, steps)| distances[1..].iter().all(|d| d.get(node) == Some(steps)))
        .unwrap()
        .0.to_owned();

    Some(center as u64)
}

pub fn part_two(input: &str) -> Option<String> {
    // We know the corners, and from each corner we know the distance to any other point (part 1).
    // Given the two distances from two adjecent corners, we can calculate the location of any
    // other point. If corner A is on 0,0 and corner B on (width, 0), and point X is a steps away
    // from A and b steps from B, then the the Y is (a + b) - width and X is (a - Y).
    // There are 8 different lines possible on (0,0) and (width, 0).

    let mut adj: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in input.lines() {
        let (node, conns) = line.split_once('-').unwrap();
        let node: usize = node.parse().unwrap();
        for conn in conns.split(',') {
            let conn: usize = conn.parse().unwrap();
            adj.entry(node).or_default().insert(conn);
            adj.entry(conn).or_default().insert(node);
        }
    }
    let corners = adj.iter()
        .filter(|&(_, conns)| conns.len() == 2)
        .map(|(&node, _)| node)
        .collect_vec();

    let distances: Vec<HashMap<usize, usize>> = corners
        .iter()
        .map(|&corner| {
            let mut dist = HashMap::from([(corner, 0usize)]);
            let mut queue = VecDeque::from([corner]);
            while let Some(node) = queue.pop_front() {
                let steps = dist[&node];
                for &neighbor in &adj[&node] {
                    if !dist.contains_key(&neighbor) {
                        dist.insert(neighbor, steps + 1);
                        queue.push_back(neighbor);
                    }
                }
            }
            dist
        })
        .collect();

    let top_lines = corners.iter()
        .enumerate()
        .flat_map(|(idx, &c)| {
            corners.clone()
                .into_iter()
                .filter_map(|nb| {
                    if nb == c { None }
                    else { Some((nb, distances[idx][&nb])) }
                })
                .sorted_by_key(|&(_, dist)| dist)
                .take(2)
                .map(|(nb, _)| (c, nb))
                .collect_vec()
        })
        .collect_vec();

    let known: [(usize, (usize, usize)); 3] = [(1, (47,30)),
                                         (2, (29,59)),
                                         (3, (56,35))];

    let get_coords = |l_c: usize, r_c: usize, node: usize| {
        let l_idx = corners.iter().position(|x| x == &l_c).unwrap();
        let r_idx = corners.iter().position(|x| x == &r_c).unwrap();
        let l_dist = distances[l_idx][&node];
        let r_dist = distances[r_idx][&node];
        let width = distances[l_idx][&r_c];
        let y = (l_dist + r_dist - width) / 2;
        let x = l_dist - y;
        (x as i64, y as i64)
    };

    // The grid is not anchored at (0,0): derive the offset from the first known light,
    // then check that the remaining known lights agree with it.
    let (first_node, (first_x, first_y)) = known[0];
    let (x, y) = top_lines.into_iter()
        .find_map(|(l_c, r_c)| {
            let (x1, y1) = get_coords(l_c, r_c, first_node);
            let (dx, dy) = (first_x as i64 - x1, first_y as i64 - y1);
            known[1..]
                .iter()
                .all(|&(node, (tx, ty))| {
                    let (x, y) = get_coords(l_c, r_c, node);
                    (x + dx, y + dy) == (tx as i64, ty as i64)
                })
                .then(|| {
                    let (x, y) = get_coords(l_c, r_c, 2026);
                    (x + dx, y + dy)
                })
        })
        .unwrap();

    Some(format!("{x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    // #[test]
    // fn test_part_two() {
    //     let result = part_two(&advent_of_code::template::read_file("examples", DAY));
    //     assert_eq!(result, None);
    // }
}

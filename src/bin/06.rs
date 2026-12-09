use std::collections::VecDeque;

use anyhow::anyhow;

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let lights_neighbors = parse_part_one(input).unwrap();

    bfs_center_light(lights_neighbors)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[derive(Default, Debug, Clone, Copy)]
struct Neighbors {
    ids: [usize; 4],
    len: usize,
}

impl Neighbors {
    /// returns true if insertion was succesful - id wasn't already in the Neighbors
    fn insert(&mut self, id: usize) -> bool {
        if self.ids[..self.len].contains(&id) {
            return false;
        }
        self.insert_no_check(id);
        true
    }

    /// always inserts at self.idx[self.len]
    fn insert_no_check(&mut self, id: usize) {
        self.ids[self.len] = id;
        self.len += 1;
    }
}

fn insert_neighbor(lights_neighbors: &mut [Neighbors], source_idx: usize, neighbor_label: u64) {
    let neigh_idx = neighbor_label as usize;

    if lights_neighbors[source_idx].insert(neigh_idx) {
        // if we just inserted the neighbor, we know we haven't seen this pair yet.
        lights_neighbors[neigh_idx].insert_no_check(source_idx);
    }
}

fn parse_part_one(input: &str) -> anyhow::Result<Vec<Neighbors>> {
    // label == index
    // assuming max possible light label is 2026
    let mut lights_neighbors: Vec<Neighbors> = vec![Neighbors::default(); 2027];

    for line in input.trim().lines() {
        let mut label = 0u64;
        let mut accumulating = false;
        let mut source_idx = None;
        // parse byte by byte
        for byte in line.as_bytes().iter() {
            let err_line = || Err(anyhow!("invalid input: {line}"));

            if byte.is_ascii_digit() {
                accumulating = true;
                // accumulate
                label = label
                    .checked_mul(10)
                    .and_then(|label| label.checked_add((byte - b'0') as u64))
                    .ok_or_else(|| anyhow!("u64 overflow"))?;

                continue;
            }

            if !accumulating || label > 2026 {
                return err_line();
            }

            // not a digit and we were just accumulating - store
            accumulating = false;
            match (*byte, source_idx) {
                (b'-', None) => {
                    let idx = label as usize;
                    source_idx = Some(idx);
                }
                (b',', Some(source_idx)) => {
                    insert_neighbor(&mut lights_neighbors, source_idx, label);
                }
                _ => {
                    return err_line();
                }
            }
            // reset for new accumulation
            label = 0;
        }

        if let Some(source_idx) = source_idx
            && accumulating
            && label <= 2026
        {
            insert_neighbor(&mut lights_neighbors, source_idx, label);
        } else {
            return Err(anyhow!("expected a neighbor at end of line: {line}"));
        }
    }

    Ok(lights_neighbors)
}

/// Breadth-first search through the lights.
/// Starts at the edges and walks inwards.
fn bfs_center_light(lights_neighbors: Vec<Neighbors>) -> Option<u64> {
    let mut discovered = vec![false; lights_neighbors.len()];
    let mut work_queue = VecDeque::new();

    for (i, neighbors) in lights_neighbors.iter().enumerate() {
        if neighbors.len == 2 || neighbors.len == 3 {
            work_queue.push_back(i);
            discovered[i] = true;
        }
    }

    let mut last_light = None;
    while let Some(idx) = work_queue.pop_front() {
        let neighbors = &lights_neighbors[idx];
        for &neigh_idx in neighbors.ids[..neighbors.len].iter() {
            if !discovered[neigh_idx] {
                work_queue.push_back(neigh_idx);
                discovered[neigh_idx] = true;
            }
        }

        last_light = Some(idx as u64);
    }

    // breadth-first-search visits lights from the boundary inward,
    // and only the center is in the final layer.
    last_light
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_final_neighbor() {
        let lights = parse_part_one("7-18,0").unwrap();
        let source = &lights[7];
        assert_eq!(source.ids[..source.len], [18, 0]);

        for line in ["7", "7-", "7-18,", "7-2027", "7-2027,8"] {
            assert!(parse_part_one(line).is_err(), "accepted {line:?}");
        }
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    /// 1  2  3  4  5
    /// 6  7  8  9 10
    ///11 12 13 14 15
    ///16 17 18 19 20
    ///21 22 23 24 25
    #[test]
    fn test_part_one_five_by_five() {
        // Lights are numbered 1 through 25, left to right across each row.
        let grid = concat!(
            "2-1,3,7\n4-3,5,9\n",
            "6-1,7,11\n8-3,7,9,13\n10-5,9,15\n",
            "12-7,11,13,17\n14-9,13,15,19\n",
            "16-11,17,21\n18-13,17,19,23\n20-15,19,25\n",
            "22-17,21,23\n24-19,23,25",
        );
        let answers = std::array::from_fn(|_| part_one(grid));
        assert_eq!(answers, [Some(13); 12]);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

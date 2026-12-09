use std::collections::VecDeque;

use anyhow::anyhow;
use rapidhash::{HashMapExt, RapidHashMap};

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let lights_neighbors = parse_part_one(input).unwrap();

    bfs_center_light(lights_neighbors)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[derive(Debug)]
struct LightNeighbors {
    label: u64,
    neighbors: Neighbors,
}

impl LightNeighbors {
    fn new(label: u64) -> Self {
        Self {
            label,
            neighbors: Default::default(),
        }
    }
}

#[derive(Default, Debug)]
struct Neighbors {
    ids: [usize; 4],
    len: usize,
}

impl Neighbors {
    fn insert(&mut self, id: usize) {
        if self.ids[..self.len].contains(&id) {
            return;
        }
        self.ids[self.len] = id;
        self.len += 1;
    }
}

fn insert_neighbor(
    lights_neighbors: &mut Vec<LightNeighbors>,
    idx_by_label: &mut RapidHashMap<u64, usize>,
    source_idx: usize,
    neighbor_label: u64,
) {
    let idx = index_for_label(idx_by_label, neighbor_label, || {
        let idx = lights_neighbors.len();
        // add neighbor
        lights_neighbors.push(LightNeighbors::new(neighbor_label));
        idx
    });

    // register neighbor with source
    lights_neighbors[idx].neighbors.insert(source_idx);
    lights_neighbors[source_idx].neighbors.insert(idx);
}

fn index_for_label(
    idx_by_label: &mut RapidHashMap<u64, usize>,
    label: u64,
    f: impl FnOnce() -> usize,
) -> usize {
    *idx_by_label.entry(label).or_insert_with(f)
}

fn parse_part_one(input: &str) -> anyhow::Result<Vec<LightNeighbors>> {
    let mut lights_neighbors = Vec::with_capacity(2026);
    let mut idx_by_label = RapidHashMap::new();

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
            } else if accumulating {
                // store
                accumulating = false;
                match *byte {
                    b'-' => {
                        if source_idx.is_some() {
                            return Err(anyhow!("invalid input: {line}"));
                        }
                        let idx = index_for_label(&mut idx_by_label, label, || {
                            let idx = lights_neighbors.len();
                            lights_neighbors.push(LightNeighbors::new(label));
                            idx
                        });
                        source_idx = Some(idx);
                        label = 0;
                    }
                    b',' => {
                        if let Some(source_idx) = source_idx {
                            insert_neighbor(
                                &mut lights_neighbors,
                                &mut idx_by_label,
                                source_idx,
                                label,
                            );
                            // reset vars
                            label = 0;
                        } else {
                            return err_line();
                        }
                    }
                    _ => {
                        return err_line();
                    }
                }
            } else {
                return err_line();
            }
        }

        if let Some(source_idx) = source_idx
            && accumulating
        {
            insert_neighbor(&mut lights_neighbors, &mut idx_by_label, source_idx, label);
        } else {
            return Err(anyhow!("expected a neighbor at end of line: {line}"));
        }
    }

    Ok(lights_neighbors)
}

/// Breadth-first search through the lights.
/// Starts at the edges and walks inwards.
fn bfs_center_light(lights_neighbors: Vec<LightNeighbors>) -> Option<u64> {
    let mut discovered = vec![false; lights_neighbors.len()];
    let mut work_queue = VecDeque::new();

    for (i, neighbors) in lights_neighbors.iter().map(|ln| &ln.neighbors).enumerate() {
        if neighbors.len == 2 || neighbors.len == 3 {
            work_queue.push_back(i);
            discovered[i] = true;
        }
    }

    let mut last_light = None;
    while let Some(index) = work_queue.pop_front() {
        let LightNeighbors { label, neighbors } = &lights_neighbors[index];
        for &neigh_index in neighbors.ids[..neighbors.len].iter() {
            if !discovered[neigh_index] {
                work_queue.push_back(neigh_index);
                discovered[neigh_index] = true;
            }
        }

        last_light = Some(*label);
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
        let source = &lights[0].neighbors;
        let labels: Vec<_> = source.ids[..source.len]
            .iter()
            .map(|&idx| lights[idx].label)
            .collect();
        assert_eq!(labels, [18, 0]);

        for line in ["7", "7-", "7-18,"] {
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

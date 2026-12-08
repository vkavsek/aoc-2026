use std::collections::VecDeque;

use anyhow::anyhow;
use rapidhash::{HashMapExt, RapidHashMap, RapidHashSet};

advent_of_code::solution!(6);

fn parse_part_one(input: &str) -> anyhow::Result<RapidHashMap<u64, RapidHashSet<u64>>> {
    let mut lights_neighbors_map = RapidHashMap::new();
    for line in input.trim().lines() {
        let (vertex, edges) = line.split_at(line.find('-').ok_or(anyhow!("Invalid input"))?);
        let vertex = vertex.parse::<u64>()?;

        for connected_vertex in edges[1..].split(',') {
            let connected_vertex = connected_vertex.parse::<u64>()?;

            lights_neighbors_map
                .entry(connected_vertex)
                .and_modify(|x: &mut RapidHashSet<_>| {
                    x.insert(vertex);
                })
                .or_insert({
                    let mut s = RapidHashSet::default();
                    s.insert(vertex);
                    s
                });

            lights_neighbors_map
                .entry(vertex)
                .and_modify(|x| {
                    x.insert(connected_vertex);
                })
                .or_insert({
                    let mut s = RapidHashSet::default();
                    s.insert(connected_vertex);
                    s
                });
        }
    }

    Ok(lights_neighbors_map)
}

pub fn part_one(input: &str) -> Option<u64> {
    let lnm = parse_part_one(input).unwrap();
    let mut discovered = RapidHashSet::default();
    let mut work_queue = VecDeque::new();

    for (light, neighbours) in &lnm {
        if neighbours.len() < 4 {
            work_queue.push_back(light);
            discovered.insert(light);
        }
    }

    let mut center_light = None;
    while let Some(light) = work_queue.pop_front() {
        let neighbors = lnm.get(light).expect("work_queue comes from lnm");
        for neig in neighbors.iter() {
            if discovered.insert(neig) {
                work_queue.push_back(neig);
            }
        }
        if work_queue.is_empty() {
            center_light = Some(*light);
        }
    }

    center_light
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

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

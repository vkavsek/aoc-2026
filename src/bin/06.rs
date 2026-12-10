use std::collections::VecDeque;

use anyhow::anyhow;
use derive_more::{Add, AddAssign, Display, From, Mul, Sub, SubAssign, Sum};
use itertools::Itertools;

advent_of_code::solution!(6);

/// Returns the label of the light at the center of the grid.
pub fn part_one(input: &str) -> Option<u64> {
    let lights_neighbors = parse_light_neighbor_map(input).unwrap();

    bfs_center_light(lights_neighbors)
}

/// Returns the coordinates of light 2026 after aligning the grid with lights 1, 2, and 3.
pub fn part_two(input: &str) -> Option<Coords> {
    locate_light(
        input,
        [(47, 30).into(), (29, 59).into(), (56, 35).into()],
        2026,
    )
}

/// Locates `light_id` using the known coordinates of lights 1, 2, and 3, in that order.
fn locate_light(input: &str, target_coords: [Coords; 3], light_id: usize) -> Option<Coords> {
    let lights_neighbors = parse_light_neighbor_map(input).unwrap();

    let corners: [usize; 4] = lights_neighbors
        .iter()
        .enumerate()
        .filter_map(|(i, ns)| (ns.len == 2).then_some(i))
        .collect_array()?;

    let start_corner = corners[0];
    let dists_to_start = distances_from(&lights_neighbors, start_corner);
    // Either adjacent corner can define the positive x-axis of the temporary grid.
    let right_corner = *corners[1..]
        .iter()
        .min_by_key(|&&id| dists_to_start[id].expect("just computed"))?;
    let dists_to_right = distances_from(&lights_neighbors, right_corner);
    let w = i32::try_from(dists_to_start[right_corner].unwrap()).expect("light label too big");

    let anchors_origin_coords: [Coords; 3] = [1, 2, 3]
        .into_iter()
        .map(|id| get_coords(&dists_to_start, &dists_to_right, w, id).unwrap())
        .collect_array()?;

    let origin_light_coords = get_coords(&dists_to_start, &dists_to_right, w, light_id).unwrap();

    let (swap, dir) = find_orientation(
        anchor_offset(&anchors_origin_coords),
        anchor_offset(&target_coords),
    )?;

    let search_light = {
        let current_offset_from1 = origin_light_coords - anchors_origin_coords[0];
        let target_coords_1 = target_coords[0];

        target_coords_1 + current_offset_from1.transform(swap, dir)
    };
    Some(search_light)
}

/// Finds an axis swap and signs that map both offsets to their target offsets.
fn find_orientation(
    origin_offsets: [Coords; 2],
    target_offsets: [Coords; 2],
) -> Option<(bool, Coords)> {
    const DIRS: [(i32, i32); 4] = [(1, 1), (-1, 1), (1, -1), (-1, -1)];
    for swap in [false, true] {
        for dir in DIRS {
            let dir = dir.into();
            if origin_offsets
                .iter()
                .zip(target_offsets)
                .all(|(origin, target)| origin.transform(swap, dir) == target)
            {
                return Some((swap, dir));
            }
        }
    }

    None
}

/// Finds the offsets from the first anchor to the other two.
fn anchor_offset(anchors_coords: &[Coords; 3]) -> [Coords; 2] {
    let [a, b, c] = *anchors_coords;
    [b - a, c - a]
}

fn get_coords(
    dists_to_start: &[Option<usize>],
    dists_to_right: &[Option<usize>],
    width: i32,
    id: usize,
) -> anyhow::Result<Coords> {
    let err = || anyhow!("{id} has no computed distances");
    let dist_for_id = |dists: &[Option<usize>], id: usize| {
        let dist = i32::try_from(dists[id].ok_or_else(err)?)?;
        Ok::<i32, anyhow::Error>(dist)
    };
    let left = dist_for_id(dists_to_start, id)?;
    let right = dist_for_id(dists_to_right, id)?;
    // The horizontal steps from the two corners add up to the width.
    // Each distance also counts the same y vertical steps.
    let y = (left + right - width) / 2;
    let x = left - y;

    Ok(Coords::from((x, y)))
}

/// Computes the fewest wires needed to reach each light from `start_id`.
/// Each light's label indexes both `lights_neighbors` and the result.
/// Unreachable lights have a distance of `None`.
fn distances_from(lights_neighbors: &[Neighbors], start_id: usize) -> Vec<Option<usize>> {
    let mut distances = vec![None; lights_neighbors.len()];
    let mut work_queue = VecDeque::new();
    distances[start_id] = Some(0);
    work_queue.push_back(start_id);

    while let Some(id) = work_queue.pop_front() {
        let dist = distances[id].expect("should be in distances");
        let neighbors = lights_neighbors[id];
        for &n_id in neighbors.ids[..usize::from(neighbors.len)].iter() {
            let n_id = n_id as usize;
            let n_dist = &mut distances[n_id];
            if n_dist.is_some() {
                continue;
            }
            *n_dist = Some(dist + 1);
            work_queue.push_back(n_id);
        }
    }
    distances
}

#[derive(
    Debug,
    Default,
    Display,
    Clone,
    Copy,
    Add,
    From,
    AddAssign,
    Sum,
    Sub,
    SubAssign,
    Mul,
    PartialEq,
    Eq,
)]
#[from((i32, i32))]
#[display("{x},{y}")]
#[mul(forward)]
pub struct Coords {
    x: i32,
    y: i32,
}
impl Coords {
    pub fn transform(self, swap: bool, dir: Self) -> Self {
        let swapped = if swap { self.swap() } else { self };
        swapped * dir
    }

    pub fn swap(self) -> Self {
        Self {
            x: self.y,
            y: self.x,
        }
    }
}

/// Stores the labels of up to four lights wired directly to one light.
#[derive(Default, Debug, Clone, Copy)]
struct Neighbors {
    ids: [u16; 4],
    len: u8,
}

impl Neighbors {
    /// Adds `id` if absent and returns whether it was added.
    fn insert(&mut self, id: u16) -> bool {
        if self.ids[..usize::from(self.len)].contains(&id) {
            return false;
        }
        self.insert_no_check(id);
        true
    }

    /// Appends `id` without checking for duplicates.
    fn insert_no_check(&mut self, id: u16) {
        self.ids[usize::from(self.len)] = id;
        self.len += 1;
    }
}

/// Records a wire between two lights in both neighbor lists.
fn insert_neighbor(lights_neighbors: &mut [Neighbors], source_id: u16, neighbor_label: u16) {
    if lights_neighbors[source_id as usize].insert(neighbor_label) {
        // A new connection is also missing from the other light's list.
        lights_neighbors[neighbor_label as usize].insert_no_check(source_id);
    }
}

/// Parses the wiring diagram into neighbor lists indexed by light label.
fn parse_light_neighbor_map(input: &str) -> anyhow::Result<Vec<Neighbors>> {
    // This input's labels fit in 0..=2026, so each label indexes its own neighbor list.
    let mut lights_neighbors: Vec<Neighbors> = vec![Neighbors::default(); 2027];

    for line in input.trim().lines() {
        let mut label = 0u16;
        let mut accumulating = false;
        let mut source_id = None;
        for byte in line.as_bytes().iter() {
            let err_line = || Err(anyhow!("invalid input: {line}"));

            if byte.is_ascii_digit() {
                accumulating = true;
                label = label * 10 + (byte - b'0') as u16;
                if label > 2026 {
                    return err_line();
                }
                continue;
            }

            if !accumulating {
                return err_line();
            }
            // The separator determines whether the label names the source or a neighbor.
            accumulating = false;
            match (*byte, source_id) {
                (b'-', None) => {
                    source_id = Some(label);
                }
                (b',', Some(source_id)) => {
                    insert_neighbor(&mut lights_neighbors, source_id, label);
                }
                _ => {
                    return err_line();
                }
            }
            label = 0;
        }

        if let Some(source_id) = source_id
            && accumulating
        {
            insert_neighbor(&mut lights_neighbors, source_id, label);
        } else {
            return Err(anyhow!("expected a neighbor at end of line: {line}"));
        }
    }

    Ok(lights_neighbors)
}

/// Finds the center of the odd square grid by searching inward from all boundary lights at once.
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
    while let Some(id) = work_queue.pop_front() {
        let neighbors = &lights_neighbors[id];
        for &neigh_id in neighbors.ids[..usize::from(neighbors.len)].iter() {
            let neigh_id = neigh_id as usize;
            if !discovered[neigh_id] {
                work_queue.push_back(neigh_id);
                discovered[neigh_id] = true;
            }
        }

        last_light = Some(id as u64);
    }

    // Only the center light lies in the final layer of the breadth-first search.
    last_light
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_coords() {
        let v = [(5, 5), (-5, -5), (0, 0), (1, -1)]
            .iter()
            .map(|&c| Coords::from(c))
            .collect_vec();
        let sum = v[0] + v[1];
        assert_eq!(sum, Coords::from((0, 0)));
        let sum = v[0] + v[2];
        assert_eq!(sum, Coords::from((5, 5)));
        let sum = v[0] + v[3];
        assert_eq!(sum, Coords::from((6, 4)));
        let sum = v[0] - v[3];
        assert_eq!(sum, Coords::from((4, 6)));
        let mult = v[0] * v[3];
        assert_eq!(mult, Coords::from((5, -5)));
        assert_eq!(mult.swap(), Coords::from((-5, 5)));
        let mult = v[1] * v[3];
        assert_eq!(mult, Coords::from((-5, 5)));
        assert_eq!(mult.swap(), Coords::from((5, -5)));
        let sum: Coords = v.into_iter().sum();
        assert_eq!(sum, Coords::from((1, -1)));
    }

    #[test]
    fn test_distances_from() {
        let input = include_str!("../../data/examples/06.txt");
        eprintln!("{input}");
        let lights = parse_light_neighbor_map(input).unwrap();
        let dists = distances_from(&lights, 3);
        assert_eq!(dists[3], Some(0));

        for i in [4, 7, 6] {
            assert_eq!(dists[i], Some(2));
        }
        assert_eq!(dists[2], Some(4));
        assert!(dists[0].is_none(), "{:?}", dists[0]);
    }

    #[test]
    fn test_parser_final_neighbor() {
        let lights = parse_light_neighbor_map("7-18,0").unwrap();
        let source = &lights[7];
        assert_eq!(source.ids[..usize::from(source.len)], [18, 0]);

        for line in [
            "7",
            "7-",
            "7-18,",
            "7-2027",
            "7-2027,8",
            "7-18446744073709551616",
        ] {
            assert!(parse_light_neighbor_map(line).is_err(), "accepted {line:?}");
        }
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    /// ```text
    ///  1  2  3  4  5
    ///  6  7  8  9 10
    /// 11 12 13 14 15
    /// 16 17 18 19 20
    /// 21 22 23 24 25
    /// ```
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
        let result = locate_light(
            &advent_of_code::template::read_file("examples", DAY),
            [(11, 20).into(), (10, 22).into(), (12, 20).into()],
            7,
        );
        assert_eq!(result, Some(Coords::from((12, 22))));
    }
}

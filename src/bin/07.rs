use std::ops::Neg;

use anyhow::anyhow;
use derive_more::Display;
use derive_more::derive::{Add, AddAssign, From, Mul, Sub, SubAssign, Sum};
use rapidhash::fast::{RapidHashMap, RapidHashSet};
use rapidhash::{HashMapExt, HashSetExt};

advent_of_code::solution!(7);

pub fn part_one(input: &str) -> Option<Coords> {
    let mut instruction_table = InstructionTable::new();
    for line in input.trim().lines() {
        instruction_table.insert_line(line);
    }

    instruction_table.search_recursive("SHOVEL")
}

pub fn part_two(input: &str) -> Option<Coords> {
    let mut instruction_table = InstructionTableAdv::new();
    let mut endpoints_to_midpoints = RapidHashMap::new();
    for line in input.trim().lines() {
        instruction_table.insert_line(&mut endpoints_to_midpoints, line);
    }

    instruction_table.search("X")
}

// ###################################
// ->     Types
// ###################################
#[derive(Debug)]
struct InstructionTable<'s>(RapidHashMap<&'s str, &'s str>);
impl<'s> InstructionTable<'s> {
    fn new() -> Self {
        InstructionTable(RapidHashMap::new())
    }

    // Return true if insertion succesful
    fn insert_line(&mut self, line: &'s str) -> bool {
        let (id, instruction) = line.split_once(' ').unwrap();
        self.0.insert(id, instruction).is_none()
    }

    fn search_recursive(&self, identifier: &str) -> Option<Coords> {
        let instr = self.0.get(&identifier)?;
        match Instruction::parse(instr).unwrap() {
            Instruction::Pos(coords) => Some(coords),
            Instruction::Offset { offs, from } => Some(self.search_recursive(from)? + offs),
            Instruction::Between { a, b } => Some(
                self.search_recursive(a)?
                    .between(&self.search_recursive(b)?),
            ),
            _ => unreachable!("Instruction::Endpoint is not inserted for part 1"),
        }
    }
}

#[derive(Debug)]
struct InstructionTableAdv<'s>(RapidHashMap<&'s str, Vec<Instruction<'s>>>);
impl<'s> InstructionTableAdv<'s> {
    fn new() -> Self {
        InstructionTableAdv(RapidHashMap::new())
    }

    fn insert_line(
        &mut self,
        end_to_mids_map: &mut RapidHashMap<(&'s str, &'s str), &'s str>,
        line: &'s str,
    ) {
        let (id, instruction) = line.split_once(' ').unwrap();
        let clue = Instruction::parse(instruction).expect("invalid instruction");

        match clue {
            Instruction::Offset { offs, from } => {
                self.0.entry(from).or_default().push(Instruction::Offset {
                    offs: -offs,
                    from: id,
                });
            }
            Instruction::Between { a, b } => {
                let (a, b) = if a > b { (b, a) } else { (a, b) };
                if let Some(&midpoint) = end_to_mids_map.get(&(a, b)) {
                    self.0.entry(id).or_default().push(Instruction::Offset {
                        offs: Coords::from((0, 0)),
                        from: midpoint,
                    });
                    self.0
                        .entry(midpoint)
                        .or_default()
                        .push(Instruction::Offset {
                            offs: Coords::from((0, 0)),
                            from: id,
                        });
                } else {
                    end_to_mids_map.insert((a, b), id);
                }
                let instr_a = Instruction::Endpoint {
                    midpoint: id,
                    other_endpoint: b,
                };
                let instr_b = Instruction::Endpoint {
                    midpoint: id,
                    other_endpoint: a,
                };
                self.0.entry(a).or_default().push(instr_a);
                self.0.entry(b).or_default().push(instr_b);
            }
            _ => {}
        };

        self.0.entry(id).or_default().push(clue);
    }

    fn search(&self, identifier: &str) -> Option<Coords> {
        let mut active = RapidHashSet::new();
        self.search_recursive(identifier, &mut active)
    }

    fn search_recursive(
        &self,
        identifier: &'s str,
        active: &mut RapidHashSet<&'s str>,
    ) -> Option<Coords> {
        if !active.insert(identifier) {
            return None;
        }
        let mut result = None;
        if let Some(instrs) = self.0.get(&identifier) {
            for inst in instrs {
                let candidate = match inst {
                    Instruction::Pos(coords) => Some(*coords),
                    Instruction::Offset { offs, from } => self
                        .search_recursive(from, active)
                        .map(|coords| coords + *offs),
                    Instruction::Between { a, b } => self
                        .search_recursive(a, active)
                        .and_then(|a| self.search_recursive(b, active).map(|b| a.between(&b))),
                    Instruction::Endpoint {
                        midpoint,
                        other_endpoint,
                    } => self
                        .search_recursive(midpoint, active)
                        .and_then(|midpoint| {
                            self.search_recursive(other_endpoint, active)
                                .map(|ot_endpoint| midpoint + (midpoint - ot_endpoint))
                        }),
                };

                match candidate {
                    None => continue,
                    Some(coords) => {
                        result = Some(coords);
                        break;
                    }
                }
            }
        }
        active.remove(identifier);

        result
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction<'s> {
    Pos(Coords),
    Offset {
        offs: Coords,
        from: &'s str,
    },
    Between {
        a: &'s str,
        b: &'s str,
    },
    Endpoint {
        midpoint: &'s str,
        other_endpoint: &'s str,
    },
}
impl<'s> Instruction<'s> {
    fn parse(s: &'s str) -> Result<Self, anyhow::Error> {
        let err = || anyhow!("invalid line {s}");
        if s.is_empty() {
            return Err(err());
        }

        if let Some(rest) = s.strip_prefix("is between ") {
            let (a, b) = rest.split_once(" and ").ok_or_else(err)?;

            return Ok(Self::Between { a, b });
        }
        if let Some(rest) = s.strip_prefix("is at ") {
            let (a, b) = rest.split_once(',').ok_or_else(err)?;
            let coords = Coords::from((a.parse()?, b.parse()?));

            return Ok(Self::Pos(coords));
        }
        if let Some(rest) = s.strip_prefix("is ") {
            let (numbers, from) = rest.split_once(" from ").ok_or_else(err)?;
            let (x, y) = numbers.split_once(',').ok_or_else(err)?;
            let offs = Coords::from((x.parse()?, y.parse()?));

            return Ok(Self::Offset { offs, from });
        }

        Err(err())
    }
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
    // given two coordinates computes their approximate mid point.
    fn between(&self, other: &Self) -> Self {
        Self {
            x: (self.x + other.x) / 2,
            y: (self.y + other.y) / 2,
        }
    }
}
impl Neg for Coords {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}

// ###################################
// ->     Tests
// ###################################
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(Coords::from((10185, 13797))));
    }

    #[test]
    #[ignore = "requires the local Day 7 puzzle input"]
    fn part_one_with_solve_input() {
        let input = advent_of_code::template::read_file("inputs", DAY);
        assert!(!input.trim().is_empty(), "data/inputs/07.txt is empty");
        assert!(part_one(&input).is_some(), "SHOVEL could not be located");
    }

    #[test]
    fn test_part_two() {
        let first = "A is +1,+0 from X\nA is at 8,8";
        let second = "A is at 8,8\nA is +1,+0 from X";

        let result = part_two(first);
        assert!(result.is_some());
        assert_eq!(result, part_two(second));
    }

    #[test]
    fn test_part_two_reverse_offset_chain() {
        let input = "A is +1,+0 from X\nB is +2,+0 from A\nB is at 8,8";
        assert_eq!(part_two(input), Some(Coords::from((5, 8))));
    }

    #[test]
    fn test_part_two_shared_midpoint() {
        let mut table = InstructionTableAdv::new();
        let mut ends_to_mids = RapidHashMap::new();
        for line in [
            "M is between A and B",
            "N is between B and A",
            "M is at 8,6",
        ] {
            table.insert_line(&mut ends_to_mids, line);
        }

        assert_eq!(table.search("N"), Some(Coords::from((8, 6))));

        let mut table = InstructionTableAdv::new();
        let mut ends_to_mids = RapidHashMap::new();
        for line in [
            "M is between A and B",
            "M is between A and X",
            "B is at 8,6",
        ] {
            table.insert_line(&mut ends_to_mids, line);
        }

        assert_eq!(table.search("X"), Some(Coords::from((8, 6))));
    }

    #[test]
    fn test_instruction_table_search() {
        let input_str = "A is at 10,10\nB is at 8,8\nC is between A and B\nD is +1,-4 from C";

        let mut it = InstructionTable::new();
        for line in input_str.lines() {
            assert!(it.insert_line(line));
        }

        let search = it.search_recursive("D");
        assert_eq!(search, Some(Coords::from((10, 5))));
    }
}

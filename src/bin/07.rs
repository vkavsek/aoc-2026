use std::collections::BTreeSet;
use std::ops::Neg;

use anyhow::anyhow;
use derive_more::Display;
use derive_more::derive::{Add, AddAssign, From, Mul, Sub, SubAssign, Sum};
use itertools::Itertools;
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
    let mut equations: Vec<Equation> = input
        .trim()
        .lines()
        .map(|line| {
            let (id, instr) = line.split_once(' ').unwrap();
            Equation::from_instruction(id, Instruction::parse(instr).unwrap())
        })
        .collect();

    let variables = equations
        .iter()
        .flat_map(|eq| eq.coefficients.keys())
        .copied()
        .collect::<BTreeSet<_>>();
    let mut pivots = Vec::with_capacity(variables.len());

    // Forward elimination
    let mut pivot_idx = 0;
    for var in variables {
        let rest = &mut equations[pivot_idx..];
        if let Some(pos) = rest.iter().position(|eq| eq.coefficients.contains_key(var)) {
            rest.swap(0, pos);
            let (pivot, others) = rest.split_first_mut().expect("guaranteed by 'pos'");
            for equation in others.iter_mut() {
                equation.eliminate(pivot, var);
            }
            pivots.push(var);
            pivot_idx += 1;
        }
    }

    // Backward substitution
    for (idx, var) in pivots.iter().copied().enumerate().rev() {
        let rest = &mut equations[..=idx];
        if let Some((pivot, others)) = rest.split_last_mut() {
            for equation in others.iter_mut() {
                equation.eliminate(pivot, var);
            }
        }
    }

    equations
        .iter()
        .filter_map(|eq| eq.solved())
        .find_map(|(id, pos)| (id == "X").then_some(pos))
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
        endpoint_pairs_to_mid: &mut RapidHashMap<(&'s str, &'s str), &'s str>,
        end_midpoint_pairs: &mut RapidHashMap<(&'s str, &'s str), &'s str>,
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
                if let Some(midpoint) = endpoint_pairs_to_mid.get(&(a, b)) {
                    self.0
                        .entry(midpoint)
                        .or_default()
                        .push(Instruction::Offset {
                            offs: Coords::from((0, 0)),
                            from: id,
                        });
                    self.0.entry(id).or_default().push(Instruction::Offset {
                        offs: Coords::from((0, 0)),
                        from: midpoint,
                    });
                } else {
                    endpoint_pairs_to_mid.insert((a, b), id);
                }
                if let Some(&other_end) = end_midpoint_pairs.get(&(id, a)) {
                    // we found midpoint + endpoint with a different destination
                    // other_end == b
                    self.0
                        .entry(other_end)
                        .or_default()
                        .push(Instruction::Offset {
                            offs: Coords::from((0, 0)),
                            from: b,
                        });
                    self.0.entry(b).or_default().push(Instruction::Offset {
                        offs: Coords::from((0, 0)),
                        from: other_end,
                    });
                } else {
                    end_midpoint_pairs.insert((id, a), b);
                }
                if let Some(&other_end) = end_midpoint_pairs.get(&(id, b)) {
                    self.0
                        .entry(other_end)
                        .or_default()
                        .push(Instruction::Offset {
                            offs: Coords::from((0, 0)),
                            from: a,
                        });
                    self.0.entry(a).or_default().push(Instruction::Offset {
                        offs: Coords::from((0, 0)),
                        from: other_end,
                    });
                } else {
                    end_midpoint_pairs.insert((id, b), a);
                }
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

/// The equations are:
/// Pos -> M is at 8,6 -> M = (8, 6)
/// Offset -> B is +4,+0 from X -> B - X = (4, 0)
/// Between -> M is between A and B -> A + B - 2M = (0, 0)
#[derive(Debug, Clone, PartialEq, Eq)]
struct Equation<'s> {
    coefficients: RapidHashMap<&'s str, i32>,
    rhs: Coords,
}
impl<'s> Equation<'s> {
    fn from_instruction(id: &'s str, instruction: Instruction<'s>) -> Self {
        let mut coefficients = RapidHashMap::new();
        match instruction {
            Instruction::Pos(coords) => {
                coefficients.insert(id, 1);
                Self {
                    coefficients,
                    rhs: coords,
                }
            }
            Instruction::Offset { offs, from } => {
                coefficients.insert(id, 1);
                coefficients.insert(from, -1);
                Self {
                    coefficients,
                    rhs: offs,
                }
            }
            Instruction::Between { a, b } => {
                coefficients.insert(a, 1);
                coefficients.insert(b, 1);
                coefficients.insert(id, -2);
                Self {
                    coefficients,
                    rhs: Coords::from((0, 0)),
                }
            }
        }
    }
    /// let E1 = self; let E2 = other;
    /// let p = signed coefficient of variable in E1;
    /// let q = signed coefficient of variable in E2;
    /// let E3 = qE1 - pE2;
    /// qp - pq = 0
    fn eliminate(&mut self, other: &Self, variable: &str) -> bool {
        if let Some(p) = self.coefficients.get(variable).copied()
            && let Some(q) = other.coefficients.get(variable).copied()
        {
            for (&k, v) in self.coefficients.iter_mut() {
                let other_v = other.coefficients.get(k).copied().unwrap_or_default();
                *v = q
                    .checked_mul(*v)
                    .unwrap()
                    .checked_sub(p.checked_mul(other_v).unwrap())
                    .unwrap();
            }
            for (&other_k, other_v) in other.coefficients.iter() {
                self.coefficients
                    .entry(other_k)
                    .or_insert_with(|| 0i32.checked_sub(p).unwrap().checked_mul(*other_v).unwrap());
            }
            self.coefficients.retain(|_, v| *v != 0);

            self.rhs.x = q
                .checked_mul(self.rhs.x)
                .unwrap()
                .checked_sub(p.checked_mul(other.rhs.x).unwrap())
                .unwrap();
            self.rhs.y = q
                .checked_mul(self.rhs.y)
                .unwrap()
                .checked_sub(p.checked_mul(other.rhs.y).unwrap())
                .unwrap();

            // normalize with GCD
            let mut divisor = self
                .coefficients
                .values()
                .copied()
                .chain([self.rhs.x, self.rhs.y])
                .fold(0, gcd);
            if self.coefficients.iter().all(|(_, v)| v.is_negative()) {
                divisor = -divisor;
            }
            if ![0, 1].contains(&divisor) {
                for coefficient in self.coefficients.values_mut() {
                    *coefficient /= divisor;
                }
                self.rhs.x /= divisor;
                self.rhs.y /= divisor;
            }

            true
        } else {
            false
        }
    }

    fn solved(&self) -> Option<(&'s str, Coords)> {
        let [(&k, &v)] = self.coefficients.iter().collect_array()?;

        (v == 1).then_some((k, self.rhs))
    }
}

/// Returns a nonnegative greatest common divisor of a & b.
/// Panics if any of the values is i32::MIN
fn gcd(a: i32, b: i32) -> i32 {
    if [a, b].contains(&i32::MIN) {
        panic!("GCD with i32::MIN");
    }
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instruction<'s> {
    Pos(Coords),
    Offset { offs: Coords, from: &'s str },
    Between { a: &'s str, b: &'s str },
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
    fn test_part_two_known_midpoint_and_endpoint_offset() {
        let input = "M is at 8,6\nM is between X and B\nB is +4,+0 from X";
        assert_eq!(part_two(input), Some(Coords::from((6, 6))));
    }

    #[test]
    fn test_part_two_shared_midpoint() {
        let mut table = InstructionTableAdv::new();
        let mut ends_to_mids = RapidHashMap::new();
        let mut mid_end_to_end = RapidHashMap::new();
        for line in [
            "M is between A and B",
            "N is between B and A",
            "M is at 8,6",
        ] {
            table.insert_line(&mut ends_to_mids, &mut mid_end_to_end, line);
        }

        assert_eq!(table.search("N"), Some(Coords::from((8, 6))));

        let mut table = InstructionTableAdv::new();
        let mut ends_to_mids = RapidHashMap::new();
        let mut mid_end_to_end = RapidHashMap::new();
        for line in [
            "M is between A and B",
            "M is between A and X",
            "B is at 8,6",
        ] {
            table.insert_line(&mut ends_to_mids, &mut mid_end_to_end, line);
        }

        assert_eq!(table.search("X"), Some(Coords::from((8, 6))));
    }

    #[test]
    fn test_eliminate_midpoint_and_offset() {
        let mut position = Equation {
            coefficients: RapidHashMap::from_iter([("M", 1)]),
            rhs: Coords::from((8, 6)),
        };
        let midpoint = Equation {
            coefficients: RapidHashMap::from_iter([("X", 1), ("B", 1), ("M", -2)]),
            rhs: Coords::from((0, 0)),
        };
        let mut offset = Equation {
            coefficients: RapidHashMap::from_iter([("B", 1), ("X", -1)]),
            rhs: Coords::from((4, 0)),
        };

        // Eliminating M gives X + B = (16, 12).
        assert!(position.eliminate(&midpoint, "M"));
        assert_eq!(
            position.coefficients,
            RapidHashMap::from_iter([("X", 1), ("B", 1)])
        );
        assert_eq!(position.rhs, Coords::from((16, 12)));

        // Eliminating B gives -2X = (-12, -12) before normalization.
        assert!(offset.eliminate(&position, "B"));
        assert_eq!(offset.coefficients, RapidHashMap::from_iter([("X", 1)]));
        assert_eq!(offset.rhs, Coords::from((6, 6)));
    }

    #[test]
    fn test_gcd() {
        let d = gcd(481, 299);
        assert_eq!(d, 13);
    }

    #[test]
    fn test_solved() {
        let mut coefficients = RapidHashMap::new();
        coefficients.insert("X", 1);
        let e = Equation {
            coefficients,
            rhs: Coords::from((8, 6)),
        };
        assert_eq!(e.solved(), Some(("X", Coords::from((8, 6)))));

        let mut coefficients = RapidHashMap::new();
        coefficients.insert("X", 1);
        coefficients.insert("B", 1);
        let e = Equation {
            coefficients,
            rhs: Coords::from((8, 6)),
        };
        assert_eq!(e.solved(), None);

        let mut coefficients = RapidHashMap::new();
        coefficients.insert("X", 3);
        let e = Equation {
            coefficients,
            rhs: Coords::from((8, 6)),
        };
        assert_eq!(e.solved(), None);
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

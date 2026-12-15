use std::ops::Neg;

use anyhow::anyhow;
use derive_more::Display;
use derive_more::derive::{Add, AddAssign, From, Mul, Sub, SubAssign, Sum};
use itertools::Itertools;
use rapidhash::HashMapExt;
use rapidhash::fast::RapidHashMap;
use smallvec::SmallVec;

advent_of_code::solution!(7);

// The first slot holds X (24). The five remaining slots are zero.
const X: u32 = 24 << (5 * 5);

/// Recursively solves for `SHOVEL`, parsing only the clues it depends on.
pub fn part_one(input: &str) -> Option<Coords> {
    let mut instruction_table = InstructionTable::new();
    for line in input.trim().lines() {
        instruction_table.insert_line(line);
    }

    instruction_table.search_recursive("SHOVEL")
}

/// Finds `X` by [row reduction](https://textbooks.math.gatech.edu/ila/row-reduction.html).
pub fn part_two(input: &str) -> Option<Coords> {
    assert_eq!(encode("X"), X);
    let mut index = InvertedIndex::with_capacity(1024);
    let mut equations = input
        .trim()
        .lines()
        .enumerate()
        .map(|(i, line)| {
            let (id, instr) = line.split_once(' ').unwrap();
            let eq = Equation::from_instruction(id, Instruction::parse(instr).unwrap());
            // Leave X out of the index so it can never be selected as a pivot.
            for name in eq
                .coefficients
                .iter()
                .filter_map(|&(name, _)| (name != X).then_some(name))
            {
                index
                    .entry(name)
                    .or_default()
                    .push(u16::try_from(i).unwrap());
            }
            Some(eq)
        })
        .collect_vec();

    // Sorting once fixes the elimination order even as individual rows gain or lose terms.
    let mut variables = index.keys().copied().collect_vec();
    variables.sort_unstable();

    for var in variables {
        let indices = index.remove(&var).expect("vars collected from index");
        let mut candidates = indices.into_iter();
        let Some(pivot_idx) = candidates.find(|&i| {
            equations[i as usize]
                .as_ref()
                .is_some_and(|eq| eq.coefficients.iter().any(|&(name, _)| name == var))
        }) else {
            continue;
        };

        // Taking the pivot leaves every other row at its original index.
        let pivot = equations[pivot_idx as usize].take().unwrap();

        pivot.eliminate_from(var, &mut equations, candidates, &mut index);
    }

    // Only X can remain in the unconsumed rows, so no back substitution is needed.
    equations
        .iter()
        .flatten()
        .filter_map(|eq| eq.solved())
        .find_map(|(id, pos)| (id == X).then_some(pos))
}

#[derive(Debug)]
struct InstructionTable<'s>(RapidHashMap<&'s str, &'s str>);
impl<'s> InstructionTable<'s> {
    fn new() -> Self {
        InstructionTable(RapidHashMap::new())
    }

    /// Stores the latest clue for this name and returns whether the name was new.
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

/// Maps each variable other than `X` to rows that may still contain it.
type InvertedIndex = RapidHashMap<u32, SmallVec<[u16; 8]>>;

/// Both axes share the same coefficients, with one right-hand side per axis.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Equation {
    coefficients: SmallVec<[(u32, i32); 4]>,
    rhs: Coords,
}
impl Equation {
    fn from_instruction<'s>(id: &str, instruction: Instruction<'s>) -> Self {
        let id = encode(id);
        let mut coefficients = SmallVec::new();
        let rhs = match instruction {
            Instruction::Pos(coords) => {
                coefficients.push((id, 1));
                coords
            }
            Instruction::Offset { offs, from } => {
                coefficients.push((id, 1));
                coefficients.push((encode(from), -1));
                offs
            }
            Instruction::Between { a, b } => {
                // A + B - 2M = 0 keeps the midpoint constraint integral.
                coefficients.push((encode(a), 1));
                coefficients.push((encode(b), 1));
                coefficients.push((id, -2));
                Coords::from((0, 0))
            }
        };

        Self { coefficients, rhs }
    }

    /// For coefficients `p` in the row and `q` in the pivot, `q * row - p * pivot` cancels the variable.
    fn eliminate_from(
        &self,
        variable: u32,
        equations: &mut [Option<Self>],
        candidate_indices: impl Iterator<Item = u16>,
        inverted_index: &mut InvertedIndex,
    ) {
        let name_to_coefficient = |(name, c): (u32, i32)| (name == variable).then_some(c);
        let q = self
            .coefficients
            .iter()
            .copied()
            .find_map(name_to_coefficient)
            .expect("pivot must contain the elim variable!");

        // Rechecking candidates lets us leave stale and duplicate entries in the index.
        for i in candidate_indices {
            let Some(equation) = &mut equations[i as usize] else {
                continue;
            };
            let Some(p) = equation
                .coefficients
                .iter()
                .copied()
                .find_map(name_to_coefficient)
            else {
                continue;
            };

            for (_, coefficient) in equation.coefficients.iter_mut() {
                *coefficient *= q;
            }
            for &(name, pivot_coefficient) in self.coefficients.iter() {
                let scaled_pivot_coef = pivot_coefficient * p;
                let coefficient =
                    equation
                        .coefficients
                        .iter_mut()
                        .find_map(|(other_name, coefficient)| {
                            (*other_name == name).then_some(coefficient)
                        });
                match coefficient {
                    Some(coefficient) => *coefficient -= scaled_pivot_coef,
                    None => {
                        // Register fill-in so later pivots can reach this row.
                        if name != X {
                            inverted_index.entry(name).or_default().push(i);
                        }
                        equation.coefficients.push((name, -scaled_pivot_coef));
                    }
                }
            }
            equation.coefficients.retain(|(_, c)| *c != 0);

            equation.rhs = equation.rhs * q - self.rhs * p;
            equation.normalize();
        }
    }

    /// Limits coefficient growth by dividing the entire row, including both coordinates, by its GCD.
    fn normalize(&mut self) {
        let mut divisor = 0;
        for c in self
            .coefficients
            .iter()
            .map(|&(_, c)| c)
            .chain([self.rhs.x, self.rhs.y])
        {
            divisor = gcd(divisor, c);
            if divisor == 1 {
                break;
            }
        }

        // Even when the GCD is one, turn a lone -X into X so solved() recognizes it.
        if self.coefficients.iter().all(|&(_, v)| v.is_negative()) {
            divisor = -divisor;
        }
        if [0, 1].contains(&divisor) {
            return;
        }
        for (_, coefficient) in self.coefficients.iter_mut() {
            *coefficient /= divisor;
        }
        self.rhs.x /= divisor;
        self.rhs.y /= divisor;
    }

    /// An integral solution for a single variable has coefficient one after normalization.
    fn solved(&self) -> Option<(u32, Coords)> {
        let [&(name, coefficient)] = self.coefficients.iter().collect_array()?;

        (coefficient == 1).then_some((name, self.rhs))
    }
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
pub struct Coords {
    x: i32,
    y: i32,
}
impl Coords {
    /// Computes the midpoint, truncating fractional coordinates toward zero.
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

/// Packs one to six uppercase ASCII letters into five-bit slots. Right padding preserves sort order.
fn encode(name: &str) -> u32 {
    assert!((1..=6).contains(&name.len()), "invalid id: {name}");
    let mut encoded = 0u32;
    for byte in name.bytes() {
        assert!(byte.is_ascii_uppercase(), "invalid id: {name}");
        encoded = encoded << 5 | u32::from(byte - b'A' + 1);
    }

    encoded << (5 * (6 - name.len()))
}

/// Panics on `i32::MIN` because its absolute value cannot fit in an `i32`.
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

#[cfg(test)]
mod tests {
    use smallvec::smallvec;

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
    fn test_eliminate_midpoint_and_offset() {
        let position = Equation {
            coefficients: SmallVec::from_iter([(encode("M"), 1)]),
            rhs: Coords::from((8, 6)),
        };
        let midpoint = Equation {
            coefficients: SmallVec::from_iter([
                (encode("X"), 1),
                (encode("B"), 1),
                (encode("M"), -2),
            ]),
            rhs: Coords::from((0, 0)),
        };
        let offset = Equation {
            coefficients: SmallVec::from_iter([(encode("B"), 1), (encode("X"), -1)]),
            rhs: Coords::from((4, 0)),
        };

        let mut equations = [Some(position), Some(offset)];
        let mut index = RapidHashMap::new();
        index.insert(encode("B"), smallvec![1]);

        // Eliminating M gives X + B = (16, 12). Only B gains a new row index.
        midpoint.eliminate_from(encode("M"), &mut equations, [0].into_iter(), &mut index);
        assert_eq!(index[&encode("B")].as_ref(), &[1, 0]);
        assert!(!index.contains_key(&encode("X")));
        let position = equations[0].take().unwrap();
        let f: SmallVec<[(u32, i32); 2]> = smallvec![(encode("X"), 1), (encode("B"), 1)];
        assert_eq!(position.coefficients, f);
        assert_eq!(position.rhs, Coords::from((16, 12)));

        // Eliminating B gives -2X = (-12, -12) before normalization.
        let candidates = index.remove(&encode("B")).unwrap().into_iter();
        position.eliminate_from(encode("B"), &mut equations, candidates, &mut index);
        let offset = equations[1].as_ref().unwrap();
        let f: SmallVec<[(u32, i32); 1]> = smallvec![(encode("X"), 1)];
        assert_eq!(offset.coefficients, f);
        assert_eq!(offset.rhs, Coords::from((6, 6)));
    }

    #[test]
    fn test_gcd() {
        let d = gcd(481, 299);
        assert_eq!(d, 13);
    }

    #[test]
    fn test_solved() {
        let mut coefficients = SmallVec::new();
        coefficients.push((encode("X"), 1));
        let e = Equation {
            coefficients,
            rhs: Coords::from((8, 6)),
        };
        assert_eq!(e.solved(), Some((encode("X"), Coords::from((8, 6)))));

        let mut coefficients = SmallVec::new();
        coefficients.push((encode("X"), 1));
        coefficients.push((encode("B"), 1));
        let e = Equation {
            coefficients,
            rhs: Coords::from((8, 6)),
        };
        assert_eq!(e.solved(), None);

        let mut coefficients = SmallVec::new();
        coefficients.push((encode("X"), 3));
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

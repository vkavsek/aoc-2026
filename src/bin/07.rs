use anyhow::anyhow;
use derive_more::{
    Display,
    derive::{Add, AddAssign, From, Mul, Sub, SubAssign, Sum},
};
use itertools::Itertools;
use rapidhash::{HashMapExt, RapidHashMap};

advent_of_code::solution!(7);

pub fn part_one(input: &str) -> Option<Coords> {
    let mut instructions = InstructionTable::new();
    for line in input.trim().lines() {
        instructions.insert_line(line);
    }

    instructions.search("SHOVEL")
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

// ###################################
// ->     Types
// ###################################
#[derive(Debug)]
struct InstructionTable<'s>(RapidHashMap<&'s str, Instruction<'s>>);
impl<'s> InstructionTable<'s> {
    fn new() -> Self {
        InstructionTable(RapidHashMap::new())
    }

    // Return true if insertion succesful
    fn insert_line(&mut self, line: &'s str) -> bool {
        let (id, instruction) = line.split_once(' ').unwrap();
        let instruction = Instruction::parse(instruction).unwrap();
        self.0.insert(id, instruction).is_none()
    }

    fn search(&self, identifier: &str) -> Option<Coords> {
        match self.0.get(&identifier)? {
            Instruction::Pos(coords) => Some(*coords),
            Instruction::Offset { offs, from } => Some(self.search(from)? + *offs),
            Instruction::Between { a, b } => Some(self.search(a)?.between(&self.search(b)?)),
        }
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
        let bytes = s.as_bytes();
        let err = || anyhow!("invalid line {s}");
        if s.is_empty() || bytes[0] != b'i' {
            return Err(err());
        }

        match bytes[3] {
            b'a' => {
                let (x, y) = s[6..].split_once(',').ok_or_else(err)?;
                let coords = Coords::from((x.parse()?, y.parse()?));

                Ok(Self::Pos(coords))
            }
            b'+' | b'-' => {
                let [numbers, from]: [&str; 2] = s[3..]
                    .split_whitespace()
                    .step_by(2)
                    .collect_array()
                    .ok_or_else(err)?;
                let (x, y) = numbers.split_once(',').ok_or_else(err)?;
                let offs = Coords::from((x.parse()?, y.parse()?));

                Ok(Self::Offset { offs, from })
            }
            b'b' => {
                let [a, b]: [&str; 2] = s[11..]
                    .split_whitespace()
                    .step_by(2)
                    .collect_array()
                    .ok_or_else(err)?;

                Ok(Self::Between { a, b })
            }
            _ => Err(err()),
        }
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
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    #[test]
    fn test_instruction_table_search() {
        let input_str = "A is at 10,10\nB is at 8,8\nC is between A and B\nD is +1,-4 from C";
        let input = [
            ("A", Instruction::Pos(Coords::from((10, 10)))),
            ("B", Instruction::Pos(Coords::from((8, 8)))),
            ("C", Instruction::Between { a: "A", b: "B" }),
            (
                "D",
                Instruction::Offset {
                    offs: Coords::from((1, -4)),
                    from: "C",
                },
            ),
        ];

        let mut it = InstructionTable::new();
        let mut it2 = InstructionTable::new();
        for ((id, instruction), line) in input.into_iter().zip(input_str.lines()) {
            let (_, instr) = line.split_once(' ').unwrap();
            let instr = Instruction::parse(instr).unwrap();
            assert_eq!(instruction, instr);

            assert!(it.0.insert(id, instruction).is_none());
            assert!(it2.insert_line(line));
        }

        let search = it.search("D");
        assert_eq!(search, Some(Coords::from((10, 5))));
        let search = it2.search("D");
        assert_eq!(search, Some(Coords::from((10, 5))));
    }
}

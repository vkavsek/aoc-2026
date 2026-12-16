//! Each step appends a reversed copy of part of the word. To recover a password
//! letter, trace its position back through those copies until it reaches the seed.
//! This lets us read the password without constructing the expanded word.
//!
//! # Notation
//!
//! - `k` is the seed length, and `m` is the password length.
//! - `s` is the step number, starting at 1. `L(s)` is the word length after step `s`.
//! - `i` is a zero-based index in the word. `j` is its offset in the appended block.
//!
//! # String growth
//!
//! Step `s` appends `s` letters. Starting from `L(0) = k`, the lengths grow as
//! `L(s) = k + 1 + 2 + … + s = k + s(s + 1)/2`.
//!
//! # Finding the step
//!
//! For `i ≥ k`, the step that introduced the letter satisfies `L(s - 1) ≤ i < L(s)`.
//! We need the smallest integer `s` satisfying `s² + s + 2k - 2i > 0`.
//! The quadratic formula gives the non-negative root `r = (√(1 + 8(i - k)) - 1)/2`.
//!
//! The inequality is strict, so `s = floor(r) + 1` even when `r` is an integer.
//! With an integer square root, the quotient before flooring is an integer or
//! a half-integer. Restoring the discarded fraction adds less than ½ to that
//! quotient, so the floor stays the same.
//!
//! # Mapping indices backward
//!
//! The appended block starts at `L(s - 1)`, so `j = i - L(s - 1)`.
//! Step `s` copies indices `s - 1` through `2s - 2` in reverse order.
//! Offset zero comes from the rightmost index, so offset `j` comes from
//! `2s - 2 - j` in the previous word.
//!
//! # Termination
//!
//! Every source index lies before the appended block. Each lookup therefore
//! decreases `i` until `i < k`, where the seed supplies the letter directly.
//!
//! # Example
//!
//! With seed `abcde`, tracing index 41 leads to seed index 1, the letter `b`.
//!
//! | Index i | Step s | Offset j | Source index |
//! |--------:|-------:|---------:|-------------:|
//! | 41 | 9 | 0 | 16 |
//! | 16 | 5 | 1 | 7 |
//! | 7 | 2 | 1 | 1 |
//!
//! # Complexity
//!
//! Since `L(s)` grows quadratically and the source index is at most `2s - 2`,
//! each lookup reduces `i` to `O(√i)`. Repeated square roots roughly halve the
//! index's bit length each time. With constant-time integer arithmetic, one
//! letter takes `O(log log i)` time and `m` letters starting at `i` take
//! `O(m log log(i + m))` time. Auxiliary space is `O(1)`, plus `O(m)` for the output.
//!
//! # References
//!
//! [Random Access to Grammar Compressed Strings](https://arxiv.org/abs/1001.1565)
//! inspired the idea of querying a string through its compact description.

use anyhow::Context;
use itertools::Itertools;

advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    let input = Input::parse(input).unwrap();

    Some(input.find_password())
}

pub fn part_two(input: &str) -> Option<String> {
    const ADD: usize = 100_000_000_000_000;
    let mut input = Input::parse(input).unwrap();
    input.start_i += ADD;

    Some(input.find_password())
}

struct Input<'s> {
    seed: &'s [u8],
    start_i: usize,
    passwd_len: usize,
}
impl<'s> Input<'s> {
    fn find_password(self) -> String {
        let mut passwd = Vec::with_capacity(self.passwd_len);
        let seed_len = self.seed.len();
        // The puzzle counts positions from 1. All indices below start at 0.
        let start_i = self.start_i - 1;

        for position in start_i..(start_i + self.passwd_len) {
            let mut index = position;
            while index >= seed_len {
                let step = ((1 + 8 * (index - seed_len)).isqrt() - 1) / 2 + 1;
                let prev_len = seed_len + (step.pow(2) - step) / 2;
                let local_index = index - prev_len;
                index = 2 * step - local_index - 2;
            }
            passwd.push(self.seed[index]);
        }
        String::from_utf8(passwd).unwrap()
    }

    fn parse(input: &'s str) -> anyhow::Result<Self> {
        let err = || format!("invalid input: {input}");
        let (seed, start_i, passwd_len) = input
            .trim()
            .lines()
            .map(|line| line.split_ascii_whitespace().next_back())
            .collect_tuple()
            .with_context(err)?;

        Ok(Self {
            // Each ASCII seed letter occupies exactly one byte.
            seed: seed.context("missing seed")?.as_bytes(),
            start_i: start_i.context("missing start index")?.parse()?,
            passwd_len: passwd_len.context("missing password len")?.parse()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("dceacbed".into()));
    }
    #[test]
    fn test_find_password() {
        let input = Input {
            seed: "abcde".as_bytes(),
            start_i: 60,
            passwd_len: 8,
        };
        let result = input.find_password();
        assert_eq!(result, "dceacbed".to_string());
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("edebcaac".into()));
    }
}

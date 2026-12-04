use itertools::Itertools;
use rayon::iter::{IndexedParallelIterator, IntoParallelRefIterator, ParallelIterator};

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let parsed = parse_input(input);
    let height = parsed.len();

    let mut squares = 0u64;
    for (row, line) in parsed.iter().enumerate() {
        let width = line.len();
        for (col, val) in line.iter().enumerate() {
            if *val == b'.' {
                continue;
            }

            for side in 1..(height - row).min(width - col) {
                let right_col = col + side;
                let bot_line = parsed[row + side];
                let corners = [line[right_col], bot_line[col], bot_line[right_col]];
                if corners == [b'#'; 3] {
                    squares += 1;
                }
            }
        }
    }

    Some(squares)
}

// TODO: bitsets?
pub fn part_two(input: &str) -> Option<u64> {
    let parsed = parse_input(input);
    let indices = parsed
        .iter()
        .map(|line| {
            line.iter()
                .enumerate()
                .filter_map(|(i, v)| (*v == b'#').then_some(i))
                .collect_vec()
        })
        .collect_vec();
    let height = parsed.len();

    // A = (prim_row, prim_col)
    // B = (prim_row + down, prim_col + right)
    // C = (prim_row + down + right, prim_col + right - down)
    // D = (prim_row + right, prim_col - down)
    let squares = indices
        .par_iter()
        .enumerate()
        .map(|(prim_row, tree_cols)| {
            let mut squares = 0;
            for &prim_col in tree_cols.iter() {
                for down in 0..(height - 1 - prim_row).min(prim_col + 1) {
                    let sec_row = prim_row + down;
                    for &sec_col in indices[sec_row].iter() {
                        if sec_col <= prim_col {
                            continue;
                        }

                        let right = sec_col - prim_col;
                        let bottom_row = sec_row + right;
                        if bottom_row >= height {
                            // advance the outer loop ( for down )
                            break;
                        }

                        let corners = [
                            parsed[bottom_row][sec_col - down],
                            parsed[prim_row + right][prim_col - down],
                        ];
                        if corners == [b'#'; 2] {
                            squares += 1;
                        }
                    }
                }
            }
            squares
        })
        .sum();

    Some(squares)
}

#[inline(always)]
fn parse_input(input: &str) -> Vec<&[u8]> {
    input.trim().lines().map(|l| l.as_bytes()).collect_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one("#####\n#####\n#####\n#####\n#####");
        assert_eq!(result, Some(30));
        let result = part_one("####\n####\n####");
        assert_eq!(result, Some(8));
    }

    #[test]
    fn test_part_two() {
        let result = part_two("#.###\n.##.#\n##.##\n.#.#.\n.##.#");
        assert_eq!(result, Some(5));
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }

    #[test]
    fn test_part_two_missing_left_corner() {
        let grid = ".#...\n..#.#\n.#...";
        assert_eq!(part_two(grid), Some(0));
    }
}

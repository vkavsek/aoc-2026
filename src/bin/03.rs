use itertools::Itertools;

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let parsed = input.trim().lines().map(|l| l.as_bytes()).collect_vec();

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
                let bot_line = &parsed[row + side];
                if [line[right_col], bot_line[col], bot_line[right_col]]
                    .iter()
                    .all(|v| *v == b'#')
                {
                    squares += 1;
                }
            }
        }
    }

    Some(squares)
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
        assert_eq!(result, Some(2));
        let result = part_one("####\n####\n####");
        assert_eq!(result, Some(8));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

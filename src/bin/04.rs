advent_of_code::solution!(4);

/// Worst case -> O(n²)
fn shortest_period(line: &str) -> u64 {
    let bytes = line.trim_matches('?').as_bytes();
    let len = bytes.len();

    'period: for period in 1..len {
        // make sure not to check offsets without pairs
        // offs + period < length
        for offs in 0..period.min(len - period) {
            let mut known_colors = bytes[offs..]
                .iter()
                .copied()
                .step_by(period)
                .filter(|byte| *byte != b'?');

            if let Some(first) = known_colors.next()
                && known_colors.any(|color| color != first)
            {
                continue 'period;
            }
        }
        return period as u64;
    }
    // fallback
    len.max(1) as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(input.trim().lines().map(shortest_period).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    Some(shortest_period(&input.replace("\n", "")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }
}

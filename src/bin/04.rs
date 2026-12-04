advent_of_code::solution!(4);

fn shortest_period(line: &str) -> u64 {
    let bytes = line.as_bytes();

    let Some(valid_id) = bytes.iter().position(|byte| *byte != b'?') else {
        return 1;
    };

    let mut result = 1;
    'outer: for period in 1..(bytes.len() - valid_id + 1) {
        'period_loop: for offs in 0..period {
            let op_id = valid_id + offs;
            let op_byte = if offs != 0 && bytes[op_id] == b'?' {
                let Some(byte) = (op_id..bytes.len()).step_by(period).skip(1).find_map(|i| {
                    let b = bytes[i];
                    (b != b'?').then_some(b)
                }) else {
                    continue 'period_loop;
                };
                byte
            } else {
                bytes[op_id]
            };

            for match_id in (op_id..bytes.len()).step_by(period).skip(1) {
                let match_byte = bytes[match_id];
                if op_byte != match_byte && match_byte != b'?' {
                    continue 'outer;
                }
            }
        }
        result = period;
        break;
    }

    result as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(input.trim().lines().map(shortest_period).sum())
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
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

use rapidhash::fast::RapidHashMap;

advent_of_code::solution!(2);

// ROYGBV
//
// 2

const WPS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn part_one(input: &str) -> Option<u64> {
    let mut cur_i = 0;
    let mut moves = 0;
    for c in input.trim().chars() {
        let des_i = WPS
            .iter()
            .position(|sc| *sc == c)
            .expect("valid instruction");

        if des_i > cur_i {
            moves += des_i - cur_i;
        } else {
            moves += 6 - (cur_i - des_i);
        }
        cur_i = des_i
    }

    Some(moves as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.trim();
    let mut hm: RapidHashMap<char, u32> = WPS.iter().map(|&c| (c, 0u32)).collect();
    for c in input.chars() {
        hm.entry(c).and_modify(|v| *v += 1);
    }

    let mut cur_i = 0;
    let mut moves = 0;

    for _ in input.chars() {
        // find valid value and its index
        let mut cval = None;
        let mut des_i = cur_i;
        for j in 0..WPS.len() {
            let index = ((6 - j) + cur_i) % 6;
            cval = WPS
                .get(index)
                .and_then(|i| hm.get_mut(i))
                .filter(move |val| **val != 0);

            if cval.is_some() {
                des_i = index;
                break;
            }
        }

        *cval.expect("non 0 value") -= 1;

        if des_i > cur_i {
            moves += des_i - cur_i;
        } else {
            moves += 6 - (cur_i - des_i);
        }
        cur_i = des_i
    }

    Some(moves as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(23));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(103));
    }
}

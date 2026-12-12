use itertools::Itertools;
use rapidhash::HashMapExt;
use rapidhash::fast::RapidHashMap;

advent_of_code::solution!(1);

fn collect(input: &str) -> RapidHashMap<u64, u32> {
    let mut hmap = RapidHashMap::new();

    for line in input.split('\n') {
        let Ok(num): Result<u64, _> = line.parse() else {
            continue;
        };
        hmap.entry(num).and_modify(|e| *e += 1).or_insert(1u32);
    }

    hmap
}

pub fn part_one(input: &str) -> Option<u64> {
    let hmap = collect(input);
    hmap.iter()
        .sorted_unstable_by(|&a, &b| Ord::cmp(b.1, a.1))
        .take(3)
        .map(|el| *el.0)
        .reduce(|acc, el| acc * el)
}

pub fn part_two(input: &str) -> Option<u64> {
    let hmap = collect(input);
    hmap.iter()
        .sorted_unstable_by(|&a, &b| Ord::cmp(a.1, b.1))
        .take(3)
        .map(|el| *el.0)
        .reduce(|acc, el| acc * el)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}

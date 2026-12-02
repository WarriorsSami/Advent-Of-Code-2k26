advent_of_code::solution!(2);

use phf::phf_map;
use std::collections::HashMap;

static COLORS2CODES: phf::Map<char, u8> = phf_map! {
    'r' => 1,
    'o' => 2,
    'y' => 3,
    'g' => 4,
    'b' => 5,
    'v' => 6,
};

static CODES2COLORS: phf::Map<u8, char> = phf_map! {
    1u8 => 'r',
    2u8 => 'o',
    3u8 => 'y',
    4u8 => 'g',
    5u8 => 'b',
    6u8 => 'v',
};

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .chars()
            .map(|c| {
                *COLORS2CODES
                    .get(&c)
                    .expect(format!("Unknown color: {}", c).as_str())
            })
            .fold((1, 0), |(waypoint, sum), x| {
                let next_wp_dist = if waypoint < x {
                    x - waypoint
                } else {
                    6 - waypoint + x
                };
                (x, sum + next_wp_dist as u64)
            })
            .1,
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let rearranged_input = {
        let freq = input
            .chars()
            .map(|c| {
                *COLORS2CODES
                    .get(&c)
                    .expect(format!("Unknown color: {}", c).as_str())
            })
            .fold(HashMap::new(), |mut freq, x| {
                freq.entry(x).and_modify(|cnt| *cnt += 1).or_insert(1);
                freq
            });

        let mut input = String::new();
        (0..*freq.get(&COLORS2CODES[&'r']).unwrap_or(&0)).for_each(|_| input.push('r'));
        for code in (2..=6).rev() {
            (0..*freq.get(&code).unwrap_or(&0)).for_each(|_| input.push(CODES2COLORS[&code]));
        }
        input
    };

    part_one(&rearranged_input)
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
        assert_eq!(result, Some(32));
    }
}

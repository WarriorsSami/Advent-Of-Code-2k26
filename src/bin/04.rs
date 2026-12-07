advent_of_code::solution!(4);

fn find_shortest_period(input: &str) -> u64 {
    let chars = input.chars().collect::<Vec<char>>();
    for k in 1..chars.len() {
        let matches = (0..k)
            .filter_map(|j| {
                let mut i = j;
                let mut last_char = chars[i];
                while i + k < chars.len()
                    && (last_char == chars[i + k] || chars[i + k] == '?' || last_char == '?')
                {
                    if chars[i + k] != '?' && last_char == '?' {
                        last_char = chars[i + k];
                    }
                    i += k;
                }

                if i + k >= chars.len() { Some(i) } else { None }
            })
            .count();

        if matches == k {
            return k as u64;
        }
    }

    chars.len() as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    input
        .lines()
        .map(|l| find_shortest_period(l))
        .sum::<u64>()
        .into()
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.split('\n').fold(String::new(), |s, l| s + l);
    find_shortest_period(input.as_str()).into()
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
        assert_eq!(result, Some(16));
    }
}

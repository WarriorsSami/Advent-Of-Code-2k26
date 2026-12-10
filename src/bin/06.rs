use std::collections::{HashMap, HashSet, VecDeque};
use std::str::FromStr;

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let mut adj = HashMap::<u64, HashSet<u64>>::new();
    input
        .lines()
        .filter_map(|line| {
            let parts = line.split("-").collect::<Vec<_>>();
            let u = u64::from_str(parts[0]).ok()?;
            let neighs: Vec<u64> = parts[1]
                .split(",")
                .filter_map(|token| u64::from_str(token).ok())
                .collect::<Vec<_>>();

            Some((u, neighs))
        })
        .for_each(|(u, neighs)| {
            for v in neighs {
                adj.entry(u).or_default().insert(v);
                adj.entry(v).or_default().insert(u);
            }
        });

    let mut q = VecDeque::new();
    let mut levels = HashMap::new();

    for (&u, neighs) in &adj {
        if neighs.len() < 4 {
            levels.entry(u).or_insert(0u32);
            q.push_back(u);
        }
    }

    while let Some(u) = q.pop_front() {
        if let Some(&level) = levels.get(&u)
            && let Some(neighs) = adj.get(&u)
        {
            for &v in neighs {
                if !levels.contains_key(&v) {
                    levels.entry(v).or_insert(level + 1);
                    q.push_back(v);
                }
            }
        }
    }

    let middle_grid = levels.iter().max_by(|&a, &b| a.1.cmp(b.1))?.0;

    Some(*middle_grid)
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
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

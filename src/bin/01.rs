use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut pq = input
        .lines()
        .map(|s| s.parse::<u64>())
        .filter_map(Result::ok)
        .fold(HashMap::new(), |mut m, id| {
            *m.entry(id).or_insert(0) += 1;
            m
        })
        .iter()
        .fold(BinaryHeap::new(), |mut pq, (&id, &count)| {
            pq.push((count, id));
            pq
        });

    let mut ans = 1;
    for _ in 0..3 {
        ans *= pq.pop().map(|(_, id)| id).unwrap_or(1);
    }

    Some(ans)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut pq = input
        .lines()
        .map(|s| s.parse::<u64>())
        .filter_map(Result::ok)
        .fold(HashMap::new(), |mut m, id| {
            *m.entry(id).or_insert(0) += 1;
            m
        })
        .iter()
        .fold(BinaryHeap::new(), |mut pq, (&id, &count)| {
            pq.push(Reverse((count, id)));
            pq
        });

    let mut ans = 1;
    for _ in 0..3 {
        ans *= pq.pop().map(|Reverse((_, id))| id).unwrap_or(1);
    }

    Some(ans)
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

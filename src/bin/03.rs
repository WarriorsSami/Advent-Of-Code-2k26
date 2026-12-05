use std::collections::{BTreeMap, BTreeSet};

advent_of_code::solution!(3);

#[derive(Debug, Ord, PartialOrd, Eq, PartialEq)]
struct Point(usize, usize);

pub fn part_one(input: &str) -> Option<u64> {
    let mut sparse_grid = BTreeMap::<usize, BTreeSet<Point>>::new();

    input.lines().enumerate().for_each(|(i, line)| {
        line.chars()
            .enumerate()
            .filter(|(_, c)| *c == '#')
            .for_each(|(j, _)| {
                sparse_grid
                    .entry(i)
                    .or_insert_with(BTreeSet::<Point>::new)
                    .insert(Point(i, j));
            })
    });

    let mut count = 0;
    for (_, row1) in &sparse_grid {
        for (idx, tree_tl) in row1.iter().enumerate() {
            for tree_tr in row1.iter().skip(idx + 1) {
                let side = tree_tr.1 - tree_tl.1;
                let tree_bl = Point(tree_tl.0 + side, tree_tl.1);
                let tree_br = Point(tree_tr.0 + side, tree_tr.1);

                if let Some(row2) = sparse_grid.get(&tree_bl.0) &&
                    row2.contains(&tree_bl) && row2.contains(&tree_br) {
                    count += 1;
                }
            }
        }
    }

    Some(count)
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
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}

use std::collections::{HashMap, HashSet, VecDeque};
use std::ops::Sub;
use std::str::FromStr;

advent_of_code::solution!(6);

fn build_adj_list(input: &str) -> HashMap<u64, HashSet<u64>> {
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

    adj
}

pub fn part_one(input: &str) -> Option<u64> {
    let adj = build_adj_list(input);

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

#[derive(Debug, Copy, Clone)]
struct Coordinate {
    x: i64,
    y: i64,
}

#[derive(Debug, Copy, Clone)]
struct Diff {
    x: i64,
    y: i64,
}

impl Diff {
    fn transform(self, transformation: Transformation) -> Self {
        let Self { mut x, mut y } = self;
        if transformation.is_mirrored {
            std::mem::swap(&mut x, &mut y);
        }

        if transformation.is_vertical_flipped {
            y = -y;
        }

        if transformation.is_horizontal_flipped {
            x = -x;
        }

        Self { x, y }
    }
}

impl Sub for Coordinate {
    type Output = Diff;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

#[derive(Debug)]
struct Transformation {
    is_mirrored: bool,
    is_vertical_flipped: bool,
    is_horizontal_flipped: bool,
}

impl Transformation {
    fn new(real_diff: Diff, grid_diff: Diff) -> Self {
        let (abs_real_x, abs_real_y) = (real_diff.x.abs(), real_diff.y.abs());
        let (abs_grid_x, abs_grid_y) = (grid_diff.x.abs(), grid_diff.y.abs());

        let is_mirrored = abs_real_x == abs_grid_y && abs_real_y == abs_grid_x;
        let is_vertical_flipped = real_diff.y.signum() != grid_diff.y.signum();
        let is_horizontal_flipped = real_diff.x.signum() != grid_diff.x.signum();

        Self {
            is_mirrored,
            is_vertical_flipped,
            is_horizontal_flipped,
        }
    }
}

fn bfs(graph: &HashMap<u64, HashSet<u64>>, start: u64) -> HashMap<u64, u64> {
    let mut q = VecDeque::new();
    let mut dist = HashMap::new();

    q.push_back(start);
    dist.insert(start, 0u64);
    while let Some(u) = q.pop_front() {
        if let Some(&d) = dist.get(&u)
            && let Some(neighs) = graph.get(&u)
        {
            for &v in neighs {
                if !dist.contains_key(&v) {
                    dist.insert(v, d + 1);
                    q.push_back(v);
                }
            }
        }
    }

    dist
}

pub fn part_two(input: &str) -> Option<String> {
    let mut real_map = HashMap::<u64, Coordinate>::new();
    let (p1, p2, p3, p4) = (1, 2, 3, 2026);
    real_map.insert(p1, Coordinate { x: 47, y: 30 });
    real_map.insert(p2, Coordinate { x: 29, y: 59 });
    real_map.insert(p3, Coordinate { x: 56, y: 35 });

    let adj = build_adj_list(input);
    let corners = adj
        .iter()
        .filter_map(|(&u, neighs)| if neighs.len() < 3 { Some(u) } else { None })
        .collect::<Vec<_>>();

    let c0 = corners[0];
    let d0 = bfs(&adj, c0);
    let c1 = *corners[1..]
        .iter()
        .min_by(|&a, &b| d0.get(a).cmp(&d0.get(b)))
        .expect("no 2nd corner found");
    let d1 = bfs(&adj, c1);
    let l = *d0.get(&c1).expect("no 1st corner found");

    let mut grid_map = adj
        .keys()
        .fold(HashMap::<u64, Coordinate>::new(), |mut acc, u| {
            let u_d0 = *d0.get(u).expect(format!("no d0 for {}", u).as_str()) as i64;
            let u_d1 = *d1.get(u).expect(format!("no d1 for {}", u).as_str()) as i64;

            acc.insert(
                *u,
                Coordinate {
                    x: (u_d0 + u_d1 - l as i64) / 2,
                    y: (u_d0 - u_d1 + l as i64) / 2,
                },
            );
            acc
        });

    let p1_real = *real_map
        .get(&p1)
        .expect("no 1st point real coordinates found");
    let p2_real = *real_map
        .get(&p2)
        .expect("no 2nd point real coordinates found");
    let real_diff = p1_real - p2_real;

    let p1_grid = *grid_map
        .get(&p1)
        .expect("no 1st point grid coordinates found");
    let p2_grid = *grid_map
        .get(&p2)
        .expect("no 2nd point grid coordinates found");
    let grid_diff = p1_grid - p2_grid;

    let p4_grid = *grid_map
        .get(&p4)
        .expect("no 4st point grid coordinates found");
    let target_grid_diff = p1_grid - p4_grid;
    let transformation = Transformation::new(real_diff, grid_diff);
    let target_real_diff = target_grid_diff.transform(transformation);
    let real_p4 = Coordinate {
        x: p1_real.x + target_real_diff.x,
        y: p1_real.y + target_real_diff.y,
    };

    Some(format!("{},{}", real_p4.x, real_p4.y))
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
        assert_eq!(result, Some("12,22".into()));
    }
}

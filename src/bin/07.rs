use std::collections::{HashMap, HashSet};
use std::ops::{Add, Div, Mul, Neg, Sub};

advent_of_code::solution!(7);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct Coordinate {
    x: i64,
    y: i64,
}

impl From<&str> for Coordinate {
    fn from(s: &str) -> Self {
        let (x, y) = s.split_once(',').expect("bad format for coordinates");
        Self {
            x: x.parse::<i64>().expect("invalid x coordinate"),
            y: y.parse::<i64>().expect("invalid y coordinate"),
        }
    }
}

impl Add for Coordinate {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Div<i64> for Coordinate {
    type Output = Self;

    fn div(self, rhs: i64) -> Self::Output {
        Self::Output {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Neg for Coordinate {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::Output {
            x: -self.x,
            y: -self.y,
        }
    }
}

impl Mul<Coordinate> for i64 {
    type Output = Coordinate;

    fn mul(self, rhs: Coordinate) -> Self::Output {
        Self::Output {
            x: self * rhs.x,
            y: self * rhs.y,
        }
    }
}

impl Sub for Coordinate {
    type Output = Coordinate;

    fn sub(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Equation<'v> {
    X {
        x: &'v str,
        pos: Coordinate,
    },
    XY {
        x: &'v str,
        deviation: Coordinate,
        y: &'v str,
    },
    XYZBetween {
        x: &'v str,
        y: &'v str,
        z: &'v str,
    },
    XYZ {
        x: &'v str,
        y: &'v str,
        z: &'v str,
    },
}

impl<'v> Equation<'v> {
    fn new(equation: &'v str) -> Equation<'v> {
        let atoms = equation.split(" ").collect::<Vec<_>>();
        if equation.contains("at") {
            let x = &atoms[0];
            let coord = Coordinate::from(atoms[3]);
            Equation::X { x, pos: coord }
        } else if equation.contains("from") {
            let x = &atoms[0];
            let coord = Coordinate::from(atoms[2]);
            let y = &atoms[4];
            Equation::XY {
                x,
                deviation: coord,
                y,
            }
        } else {
            let x = &atoms[0];
            let y = &atoms[3];
            let z = &atoms[5];
            Equation::XYZBetween { x, y, z }
        }
    }

    fn solve(
        variable: &'v str,
        equations: &HashMap<&'v str, HashSet<Equation<'v>>>,
        seen: &mut HashSet<Equation<'v>>,
    ) -> Option<Coordinate> {
        if let Some(sibling_equations) = equations.get(variable) {
            for &equation in sibling_equations {
                if seen.contains(&equation) {
                    continue;
                }

                seen.insert(equation);

                match equation {
                    Equation::X { pos, .. } => {
                        // eprintln!("{variable} = {pos:?}");
                        return Some(pos);
                    }
                    Equation::XY { deviation, y, .. } => {
                        if let Some(y_val) = Self::solve(y, equations, seen) {
                            // eprintln!("{variable} = {deviation:?} + (y={y_val:?})");
                            return Some(deviation + y_val);
                        }
                    }
                    Equation::XYZBetween { y, z, .. } => {
                        if let Some(y_val) = Self::solve(y, equations, seen)
                            && let Some(z_val) = Self::solve(z, equations, seen)
                        {
                            // eprintln!("{variable} = ((y={y_val:?}) + (z={z_val:?})) / 2");
                            return Some((y_val + z_val) / 2);
                        }
                    }
                    Equation::XYZ { y, z, .. } => {
                        if let Some(y_val) = Self::solve(y, equations, seen)
                            && let Some(z_val) = Self::solve(z, equations, seen)
                        {
                            // eprintln!("{variable} = 2*(y={y_val:?}) - (z={z_val:?})");
                            return Some(2 * y_val - z_val);
                        }
                    }
                }
            }

            None
        } else {
            None
        }
    }
}

pub fn part_one(input: &str) -> Option<String> {
    let equations = input.lines().map(|line| Equation::new(line)).fold(
        HashMap::<&str, HashSet<Equation>>::new(),
        |mut acc, equation| {
            match equation {
                Equation::X { x, .. } => {
                    acc.entry(x).or_default().insert(equation);
                }
                Equation::XY { x, deviation, y } => {
                    acc.entry(x).or_default().insert(equation);
                    acc.entry(y).or_default().insert(Equation::XY {
                        x: y,
                        deviation: -deviation,
                        y: x,
                    });
                }
                Equation::XYZBetween { x, y, z } => {
                    acc.entry(x).or_default().insert(equation);
                    acc.entry(y)
                        .or_default()
                        .insert(Equation::XYZ { x: y, y: x, z });
                    acc.entry(z)
                        .or_default()
                        .insert(Equation::XYZ { x: z, y: x, z: y });
                }
                Equation::XYZ { x, .. } => {
                    acc.entry(x).or_default().insert(equation);
                }
            };
            acc
        },
    );

    // eprintln!("{equations:?}");

    Equation::solve("SHOVEL", &equations, &mut Default::default())
        .map(|coord| format!("{},{}", coord.x, coord.y))
}

pub fn part_two(input: &str) -> Option<String> {
    let equations = input.lines().map(|line| Equation::new(line)).fold(
        HashMap::<&str, HashSet<Equation>>::new(),
        |mut acc, equation| {
            match equation {
                Equation::X { x, .. } => {
                    acc.entry(x).or_default().insert(equation);
                }
                Equation::XY { x, deviation, y } => {
                    acc.entry(x).or_default().insert(equation);
                    acc.entry(y).or_default().insert(Equation::XY {
                        x: y,
                        deviation: -deviation,
                        y: x,
                    });
                }
                Equation::XYZBetween { x, y, z } => {
                    acc.entry(x).or_default().insert(equation);
                    acc.entry(y)
                        .or_default()
                        .insert(Equation::XYZ { x: y, y: x, z });
                    acc.entry(z)
                        .or_default()
                        .insert(Equation::XYZ { x: z, y: x, z: y });
                }
                Equation::XYZ { x, .. } => {
                    acc.entry(x).or_default().insert(equation);
                }
            };
            acc
        },
    );

   todo!("Solve using weighted union-find")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("10185,13797".into()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some("12,10".into()));
    }
}

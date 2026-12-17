use std::{fmt, str::FromStr};

use aoc26::*;
use itertools::Itertools;

#[derive(Debug)]
enum Instructions {
    Posit(String, i64, i64),
    Delta(String, i64, i64, String),
    Tween(String, String, String),
}

impl FromStr for Instructions {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        dbg!(s);
        if let Some((a, b)) = s.split_once(" is between ") {
            let (x, y) = b.split_once(" and ").unwrap();
            Ok(Instructions::Tween(
                a.to_string(),
                x.to_string(),
                y.to_string(),
            ))
        } else if let Some((a, b)) = s.split_once(" is at ") {
            let (x, y) = b.split_once(',').unwrap();
            Ok(Instructions::Posit(
                a.to_string(),
                x.parse().unwrap(),
                y.parse().unwrap(),
            ))
        } else {
            let (a, rest) = s.split_once(" is ").unwrap();
            let (crds, from) = rest.split_once(" from ").unwrap();
            let (x, y) = crds.split_once(',').unwrap();
            Ok(Instructions::Delta(
                a.to_string(),
                x.parse().unwrap(),
                y.parse().unwrap(),
                from.to_string(),
            ))
        }
    }
}

fn solve_1(input: &str) -> String {
    let ins: Vec<Instructions> = input.lines().map(str::parse).flatten().collect_vec();
    dbg!(ins);
    "".to_string()
}

fn solve_2(input: &str) -> u64 {
    (input.len() - input.len()) as u64
}

fn main() {
    auto_solve(solve_1, solve_2);
}

#[cfg(test)]
mod tests {

    use super::*;

    static TEST_INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_1() {
        assert_eq!(solve_1(TEST_INPUT), "10185,13797");
    }

    #[test]
    fn test_2() {
        assert_eq!(solve_2(TEST_INPUT), 0);
    }
}

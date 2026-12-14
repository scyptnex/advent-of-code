use aoc26::*;
use itertools::Itertools;
use std::{collections::HashSet, str::FromStr};

#[derive(Debug)]
enum Btn {
    Backspace,
    Octal,
    Num(u64),
    Mult(u64),
    Div(u64),
    Swap(u8, u8),
}

impl FromStr for Btn {
    type Err = ();

    fn from_str(full: &str) -> Result<Self, Self::Err> {
        let full = full.trim();
        let s = &full[1..full.len() - 1];
        if s == "oct" {
            Ok(Btn::Octal)
        } else if s == "bksp" {
            Ok(Btn::Backspace)
        } else if let Some((l, r)) = s.split_once("->") {
            Ok(Btn::Swap(l.parse().unwrap(), r.parse().unwrap()))
        } else if let Some((_, v)) = s.split_once('*') {
            Ok(Btn::Mult(v.parse().unwrap()))
        } else if let Some((_, v)) = s.split_once('/') {
            Ok(Btn::Div(v.parse().unwrap()))
        } else {
            Ok(Btn::Num(s.parse().unwrap()))
        }
    }
}

fn apply(val: u64, btn: &Btn) -> u64 {
    match btn {
        Btn::Backspace => val / 10,
        Btn::Octal => format!("{:o}", val).parse().unwrap(),
        Btn::Num(n) => val * 10 + n,
        Btn::Mult(n) => val * n,
        Btn::Div(n) => val / n,
        Btn::Swap(s, t) => {
            let s = String::from_utf8(
                format!("{}", val)
                    .as_bytes()
                    .iter()
                    .map(|b| if *b == b'0' + s { b'0' + *t } else { *b })
                    .collect_vec(),
            );
            s.unwrap().parse().unwrap()
        }
    }
}

fn solve_1(input: &str) -> u64 {
    let btns = input
        .split(" ")
        .map(str::parse::<Btn>)
        .flatten()
        .collect_vec();
    let mut set = HashSet::new();
    for b1 in &btns {
        for b2 in &btns {
            for b3 in &btns {
                let v = 0;
                let v = apply(v, b1);
                let v = apply(v, b2);
                let v = apply(v, b3);
                set.insert(v);
            }
        }
    }
    set.iter().sum()
}

fn solve_2(input: &str) -> u64 {
    let btns = input
        .split(" ")
        .map(str::parse::<Btn>)
        .flatten()
        .collect_vec();
    let mut worklist = vec![0];
    let mut set: HashSet<u64> = worklist.iter().copied().collect();
    while let Some(item) = worklist.pop() {
        for bt in &btns {
            let nxt = apply(item, bt);
            if nxt >= 10000 {
                continue;
            }
            if set.insert(nxt) {
                worklist.push(nxt);
            }
        }
    }
    set.iter().sum()
}

fn main() {
    auto_solve(solve_1, solve_2);
}

#[cfg(test)]
mod tests {

    use super::*;

    static TEST_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_1() {
        assert_eq!(solve_1(TEST_INPUT), 4268);
    }

    #[test]
    fn test_2() {
        assert_eq!(solve_2(TEST_INPUT), 35332647);
    }
}

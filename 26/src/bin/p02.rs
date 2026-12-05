use aoc26::*;
use std::collections::HashMap;

fn seq(c: &u8) -> u64 {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => panic!(),
    }
}

fn dst(cur: &u8, nxt: &u8) -> u64 {
    let cs = seq(cur);
    let ns = seq(nxt);
    if ns <= cs {
        ns + 6 - cs
    } else {
        ns - cs
    }
}

fn solve_1(input: &str) -> u64 {
    let mut cur = b'r';
    let mut dist = 0;
    for c in input.as_bytes() {
        if c.is_ascii_whitespace() {
            continue;
        }
        dist += dst(&cur, c);
        cur = *c;
    }
    dist
}

fn solve_2(input: &str) -> u64 {
    let mut hist = HashMap::<u8, usize>::new();
    for c in input.as_bytes() {
        if c.is_ascii_whitespace() {
            continue;
        }
        *hist.entry(*c).or_default() += 1;
    }
    let mut dist = 0;
    let mut cur = b'r';
    loop {
        let e = hist.entry(cur).or_default();
        if *e > 0 {
            *e -= 1;
            dist += 6;
            continue;
        }
        let nxt: Option<(u64, u8)> = hist
            .iter()
            .filter(|(_, v)| **v > 0)
            .map(|(k, _)| (dst(&cur, k), *k))
            .max();
        match nxt {
            None => break,
            Some((d, v)) => {
                cur = v;
                dist += d;
                *hist.get_mut(&v).unwrap() -= 1;
            }
        };
    }
    dist
}

fn main() {
    auto_solve(solve_1, solve_2);
}

#[cfg(test)]
mod tests {

    use super::*;

    static TEST_INPUT: &str = "obbvb";

    #[test]
    fn test_1() {
        assert_eq!(solve_1(TEST_INPUT), 16);
        assert_eq!(solve_1("roygbv"), 11);
        assert_eq!(solve_1("vbgyor"), 30);
        assert_eq!(solve_1("vvvvvv"), 35);
    }

    #[test]
    fn test_2() {
        assert_eq!(solve_2("rybryb"), 32);
        assert_eq!(solve_2("vrvbvg"), 33);
        assert_eq!(solve_2("groovyyoyo"), 55);
        assert_eq!(solve_2("roygbvroygbvroygbv"), 103);
    }
}

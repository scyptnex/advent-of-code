use aoc26::*;
use itertools::Itertools;
use std::collections::HashMap;

fn solve_1(input: &str) -> u64 {
    let mut hist = HashMap::<u64, usize>::new();
    input
        .lines()
        .map(str::parse::<u64>)
        .flatten()
        .for_each(|n| {
            *hist.entry(n).or_default() += 1;
        });
    hist.iter()
        .sorted_by_key(|(_, v)| -(**v as i32))
        .take(3)
        .map(|(k, _)| k)
        .product()
}
fn solve_2(input: &str) -> u64 {
    let mut hist = HashMap::<u64, usize>::new();
    input
        .lines()
        .map(str::parse::<u64>)
        .flatten()
        .for_each(|n| {
            *hist.entry(n).or_default() += 1;
        });
    hist.iter()
        .sorted_by_key(|(_, v)| (**v as i32))
        .take(3)
        .map(|(k, _)| k)
        .product()
}

fn main() {
    auto_solve(solve_1, solve_2);
}

#[cfg(test)]
mod tests {

    use super::*;

    static TEST_INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_1() {
        assert_eq!(solve_1(TEST_INPUT), 186276);
    }

    #[test]
    fn test_2() {
        assert_eq!(solve_2(TEST_INPUT), 193050);
    }
}

use aoc26::*;
use itertools::Itertools;

fn solve_1(input: &str) -> u64 {
    let rows: Vec<Vec<bool>> = input
        .lines()
        .map(|l| l.chars().map(|c| c == '#').collect_vec())
        .collect_vec();
    let mut count = 0;
    for (r, row) in rows.iter().enumerate() {
        for (c, is_tree) in row.iter().enumerate() {
            if !is_tree {
                continue;
            }
            for c2 in c + 1..row.len() {
                if !row[c2] {
                    continue;
                }
                let r2 = (c2 - c) + r;
                if r2 >= rows.len() {
                    continue;
                }
                if rows[r2][c] && rows[r2][c2] {
                    count += 1;
                }
            }
        }
    }
    count
}

fn stride((r, c): (i64, i64), rs: i64, cs: i64) -> (i64, i64) {
    (r + rs, c + cs)
}

fn corners(
    r1: usize,
    c1: usize,
    rstride: i64,
    cstride: i64,
) -> ((i64, i64), (i64, i64), (i64, i64), (i64, i64)) {
    let s1 = (r1 as i64, c1 as i64);
    let s2 = stride(s1, rstride, cstride);
    let s3 = stride(s2, cstride, -rstride);
    let s4 = stride(s3, -rstride, -cstride);
    (s1, s2, s3, s4)
}

fn solve_2(input: &str) -> u64 {
    let rows: Vec<Vec<bool>> = input
        .lines()
        .map(|l| l.chars().map(|c| c == '#').collect_vec())
        .collect_vec();
    let mut count = 0;
    let rs = rows.len() as i64;
    let cs = rows[0].len() as i64;
    let is_in =
        |(rr, cc)| rr >= 0 && rr < rs && cc >= 0 && cc < cs && rows[rr as usize][cc as usize];
    for (r, row) in rows.iter().enumerate() {
        for (c, is_tree) in row.iter().enumerate() {
            if !is_tree {
                continue;
            }
            for rstride in 1..(rs - r as i64) {
                for cstride in 0..(cs - c as i64) {
                    let (s1, s2, s3, s4) = corners(r, c, rstride, cstride);
                    assert!(is_in(s1));
                    if is_in(s2) && is_in(s3) && is_in(s4) {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

fn main() {
    auto_solve(solve_1, solve_2);
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_1() {
        assert_eq!(
            solve_1(
                "#.#.#
.....
#.#.#
.....
#.#.#"
            ),
            5
        );
        assert_eq!(
            solve_1(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            1
        );
        assert_eq!(
            solve_1(
                "#...#..
.......
..#...#
.......
#...#..
.......
..#...#"
            ),
            2
        );
        assert_eq!(
            solve_1(
                "#####
#####
#####
#####
#####"
            ),
            30
        );
    }

    #[test]
    fn test_2() {
        assert_eq!(
            solve_2(
                "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#"
            ),
            6
        );
        assert_eq!(
            solve_2(
                "..#....
....#..
.#....#
...#...
#....#.
..#....
....#.."
            ),
            6
        );
        assert_eq!(
            solve_2(
                "#.###
.##.#
##.##
.#.#.
.##.#"
            ),
            5
        );
        assert_eq!(
            solve_2(
                "#######
#######
#######
#######
#######
#######
#######"
            ),
            196
        );
    }
}

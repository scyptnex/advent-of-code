use aoc26::*;

fn all_ins_seq(seq: &str, trial: usize, pos: usize) -> bool {
    let mut cur = b'?';
    for mult in 0.. {
        let i = pos + mult * trial;
        if i >= seq.len() {
            return true;
        }
        let cp = seq.as_bytes()[i];
        // println!("{} {} {}", trial, i, cp as char);
        if cp == b'?' {
            continue;
        } else if cur == b'?' {
            cur = cp;
        } else if cp != cur {
            return false;
        }
    }
    panic!();
}

fn best_seq_len(seq: &str) -> u64 {
    if seq.is_empty() {
        return 0;
    }
    // dbg!(seq);
    for trial in 1..seq.len() {
        if (0..trial).any(|pos| !all_ins_seq(seq, trial, pos)) {
            continue;
        }
        // dbg!(trial);
        return trial as u64;
    }
    seq.len() as u64
}

fn solve_1(input: &str) -> u64 {
    input.lines().map(best_seq_len).sum()
}

fn solve_2(input: &str) -> u64 {
    let ns: String = input.lines().collect();
    best_seq_len(&ns)
}

fn main() {
    auto_solve(solve_1, solve_2);
}

#[cfg(test)]
mod tests {

    use super::*;

    static TEST_INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";

    #[test]
    fn test_1() {
        assert_eq!(solve_1(TEST_INPUT), 16);
    }

    #[test]
    fn test_2() {
        assert_eq!(
            solve_2(
                "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
"
            ),
            16
        );
    }
}

use std::collections::{HashMap, HashSet};

use aoc26::*;

fn solve_1(input: &str) -> u64 {
    let mut adj = HashMap::<u64, HashSet<u64>>::new();
    for l in input.lines() {
        let (s, tt) = l.split_once('-').unwrap();
        let s = s.parse().unwrap();
        for t in tt.split(',') {
            let t = t.parse().unwrap();
            adj.entry(s).or_default().insert(t);
            adj.entry(t).or_default().insert(s);
        }
    }
    let mut dist = HashMap::new();
    let mut wl: Vec<u64> = adj
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .inspect(|k| {
            dist.insert(*k, 0);
        })
        .collect();
    while !wl.is_empty() {
        let mut nxt = Vec::new();
        for item in wl {
            for a in &adj[&item] {
                if dist.contains_key(a) {
                    continue;
                }
                dist.insert(*a, dist[&item] + 1);
                nxt.push(*a);
            }
        }
        wl = nxt;
    }
    *dist.iter().max_by_key(|kv| kv.1).unwrap().0
}

type Crd = (i64, i64);

fn solve_2x(input: &str, l1: Crd, l2: Crd, l3: Crd, id: u64) -> Crd {
    let mut adj = HashMap::<u64, HashSet<u64>>::new();
    for l in input.lines() {
        let (s, tt) = l.split_once('-').unwrap();
        let s = s.parse().unwrap();
        for t in tt.split(',') {
            let t = t.parse().unwrap();
            adj.entry(s).or_default().insert(t);
            adj.entry(t).or_default().insert(s);
        }
    }
    let corners: Vec<u64> = adj
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect();
    let edges: HashSet<u64> = adj
        .iter()
        .filter(|(_, v)| v.len() == 3)
        .map(|(k, _)| *k)
        .collect();
    let mut corener_connected_edges = HashMap::new();
    for c in &corners {
        let mut connected = HashSet::new();
        let mut wl = vec![*c];
        while let Some(item) = wl.pop() {
            for a in adj[&item].iter().filter(|a| edges.contains(*a)) {
                if connected.contains(a) {
                    continue;
                }
                connected.insert(*a);
                wl.push(*a);
            }
        }
        corener_connected_edges.insert(c, connected);
    }
    //arbitrary
    let top_left = corners[0];
    let top_repr = corener_connected_edges[&top_left].iter().next().unwrap();
    let top_right = corners
        .iter()
        .skip(1)
        .filter(|c| corener_connected_edges[c].contains(top_repr))
        .next()
        .unwrap();
    let left_repr = corener_connected_edges[&top_left]
        .difference(&corener_connected_edges[&top_right])
        .next()
        .unwrap();
    let bottom_left = corners
        .iter()
        .skip(1)
        .filter(|c| corener_connected_edges[c].contains(left_repr))
        .next()
        .unwrap();
    let tops = corener_connected_edges[&top_left]
        .intersection(&corener_connected_edges[&top_right])
        .copied()
        .collect::<HashSet<u64>>();
    let lefts = corener_connected_edges[&top_left]
        .intersection(&corener_connected_edges[&bottom_left])
        .copied()
        .collect::<HashSet<u64>>();
    assert!(tops.len() == lefts.len()); // square
    let side_len: i64 = tops.len() as i64 + 2;
    let mut coords = HashMap::new();
    let mut pieces = HashMap::new();
    coords.insert(top_left, (0, 0));
    pieces.insert((0, 0), top_left);
    for r in 0..side_len {
        for c in 0..side_len {
            if pieces.contains_key(&(r, c)) {
                println!("{}, {}, {}", r, c, pieces[&(r, c)]);
                continue;
            }
            let nxt = if r == 0 {
                let lefter = pieces[&(r, c - 1)];
                *adj[&lefter]
                    .intersection(&tops)
                    .filter(|v| !coords.contains_key(v))
                    .next()
                    .unwrap_or(top_right)
            } else if c == 0 {
                let upper = pieces[&(r - 1, c)];
                *adj[&upper]
                    .intersection(&lefts)
                    .filter(|v| !coords.contains_key(v))
                    .next()
                    .unwrap_or(bottom_left)
            } else {
                let lefter = pieces[&(r, c - 1)];
                let upper = pieces[&(r - 1, c)];
                *adj[&upper]
                    .intersection(&adj[&lefter])
                    .filter(|v| !coords.contains_key(v))
                    .next()
                    .unwrap()
            };
            coords.insert(nxt, (r, c));
            pieces.insert((r, c), nxt);
        }
    }

    let og1: Crd = coords[&1];
    let og2: Crd = coords[&2];
    let og3: Crd = coords[&3];
    let transl = |c: Crd, t: (i64, i64, bool)| -> Crd {
        if t.2 {
            (c.0 * t.0, c.1 * t.1)
        } else {
            (c.1 * t.1, c.0 * t.0)
        }
    };
    for xtf in [1, -1] {
        for ytf in [1, -1] {
            for stf in [true, false] {
                let c1 = transl(og1, (xtf, ytf, stf));
                let c2 = transl(og2, (xtf, ytf, stf));
                let c3 = transl(og3, (xtf, ytf, stf));
                if c1.0 - l1.0 == c2.0 - l2.0 && c1.1 - l1.1 == c2.1 - l2.1 {
                    let xd = (l1.0 * c2.0 - l2.0 * c1.0) / (c2.0 - c1.0);
                    let yd = (l1.1 * c2.1 - l2.1 * c1.1) / (c2.1 - c1.1);
                    assert!(c1.0 + xd == l1.0);
                    assert!(c2.0 + xd == l2.0);
                    assert!(c3.0 + xd == l3.0);
                    assert!(c1.1 + yd == l1.1);
                    assert!(c2.1 + yd == l2.1);
                    assert!(c3.1 + yd == l3.1);
                    let tn = transl(coords[&id], (xtf, ytf, stf));
                    return (tn.0 + xd, tn.1 + yd);
                }
            }
        }
    }
    (0, 0)
}

fn solve_2(input: &str) -> String {
    let ab = solve_2x(input, (47, 30), (29, 59), (56, 35), 2026);
    format!("{},{}", ab.0, ab.1)
}

fn main() {
    auto_solve(solve_1, solve_2);
}

#[cfg(test)]
mod tests {

    use super::*;

    static TEST_INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_1() {
        assert_eq!(solve_1(TEST_INPUT), 6);
    }

    #[test]
    fn test_2() {
        assert_eq!(
            solve_2x(TEST_INPUT, (11, 20), (10, 22), (12, 20), 7),
            (12, 22)
        );
    }
}

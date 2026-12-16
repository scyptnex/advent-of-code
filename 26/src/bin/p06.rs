use std::collections::{HashMap, HashSet};

use aoc26::*;
use itertools::Itertools;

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
    // 0-1 = top
    // 1-2 = right
    // 2-3 = bottom
    // 4-0 = left
    dbg!(corener_connected_edges);
    dbg!(top_left, top_right, bottom_left);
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

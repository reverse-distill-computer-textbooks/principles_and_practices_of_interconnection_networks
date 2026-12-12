//! Cycle detection on an abstract directed channel-dependency graph.
use std::collections::{BTreeSet, VecDeque};

fn has_cycle(n: usize, edges: &[(usize, usize)]) -> Result<bool, &'static str> {
    let mut successors = vec![BTreeSet::new(); n];
    let mut incoming = vec![0; n];
    for &(u, v) in edges {
        if u >= n || v >= n {
            return Err("edge endpoint outside graph");
        }
        if successors[u].insert(v) {
            incoming[v] += 1;
        }
    }
    let mut ready: VecDeque<_> = (0..n).filter(|&v| incoming[v] == 0).collect();
    let mut removed = 0;
    while let Some(u) = ready.pop_front() {
        removed += 1;
        for &v in &successors[u] {
            incoming[v] -= 1;
            if incoming[v] == 0 {
                ready.push_back(v);
            }
        }
    }
    Ok(removed != n)
}

fn main() {
    let path = [(0, 1), (1, 2)];
    let closed = [(0, 1), (1, 2), (2, 0)];
    println!("path: cycle={}", has_cycle(3, &path).unwrap());
    println!("closed path: cycle={}", has_cycle(3, &closed).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some_order(edges: &[(usize, usize)]) -> bool {
        for a in 0..4 {
            for b in 0..4 {
                for c in 0..4 {
                    for d in 0..4 {
                        let ranks = [a, b, c, d];
                        if (0..4).all(|i| (i+1..4).all(|j| ranks[i] != ranks[j]))
                            && edges.iter().all(|&(u, v)| ranks[u] < ranks[v]) {
                            return true;
                        }
                    }
                }
            }
        }
        false
    }

    #[test]
    fn exhaustive_against_permutation_oracle() {
        let options: Vec<_> = (0..4).flat_map(|u| (0..4).filter(move |&v| u != v)
                                      .map(move |v| (u, v))).collect();
        for mask in 0..(1 << options.len()) {
            let edges: Vec<_> = options.iter().enumerate()
                .filter_map(|(i, &e)| (mask & (1 << i) != 0).then_some(e)).collect();
            assert_eq!(has_cycle(4, &edges), Ok(!some_order(&edges)), "mask={mask}");
        }
    }

    #[test]
    fn handles_empty_duplicate_self_and_invalid_edges() {
        assert_eq!(has_cycle(0, &[]), Ok(false));
        assert_eq!(has_cycle(2, &[(0, 1), (0, 1)]), Ok(false));
        assert_eq!(has_cycle(1, &[(0, 0)]), Ok(true));
        assert!(has_cycle(2, &[(2, 0)]).is_err());
    }
}

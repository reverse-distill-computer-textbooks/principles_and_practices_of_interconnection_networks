//! Maximum-cardinality allocation in one abstract switch cycle.
use std::collections::VecDeque;

fn maximum_matching(requests: &[Vec<bool>]) -> Result<Vec<(usize, usize)>, &'static str> {
    let m = requests.first().map_or(0, Vec::len);
    if requests.iter().any(|row| row.len() != m) {
        return Err("request matrix must be rectangular");
    }
    let mut grant: Vec<Option<usize>> = vec![None; requests.len()];
    let mut owner: Vec<Option<usize>> = vec![None; m];
    for root in 0..requests.len() {
        let mut parent = vec![None; m];
        let mut todo = VecDeque::from([root]);
        while let Some(u) = todo.pop_front() {
            for (v, &request) in requests[u].iter().enumerate() {
                if !request || parent[v].is_some() {
                    continue;
                }
                parent[v] = Some(u);
                if let Some(matched) = owner[v] {
                    todo.push_back(matched);
                    continue;
                }
                // Reverse the discovered alternating path from a free output.
                let mut next = Some(v);
                while let Some(output) = next {
                    let input = parent[output].expect("BFS reached each path output");
                    next = grant[input].replace(output);
                    owner[output] = Some(input);
                }
                todo.clear();
                break;
            }
        }
    }
    Ok(grant.into_iter().enumerate().filter_map(|(u,v)| v.map(|v| (u,v))).collect())
}

fn main() {
    let requests = [vec![true, true], vec![true, false]];
    let grants: Vec<_> = maximum_matching(&requests).unwrap().into_iter()
        .map(|(u, v)| format!("{u}->{v}")).collect();
    println!("matching: {}", grants.join(", "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_three_by_three_against_labeling_oracle() {
        for mask in 0..512 {
            let r: Vec<Vec<bool>> = (0..3).map(|u| (0..3)
                .map(|v| mask & (1 << (3*u+v)) != 0).collect()).collect();
            let got = maximum_matching(&r).unwrap();
            let mut best = 0;
            // Any partial matching extends to a complete permutation if
            // missing edges are allowed in the extension and not counted.
            for a in 0..3 {
                for b in 0..3 {
                    for c in 0..3 {
                        if a != b && a != c && b != c {
                            let candidate = [a,b,c].into_iter().enumerate()
                                .filter(|&(u,v)| r[u][v]).count();
                            best = best.max(candidate);
                        }
                    }
                }
            }
            assert_eq!(got.len(), best, "mask={mask}");
            for (i, &(u, v)) in got.iter().enumerate() {
                assert!(r[u][v] && got[..i].iter().all(|&(j,k)| j != u && k != v));
            }
        }
    }

    #[test]
    fn empty_rectangular_and_augmenting_path() {
        assert_eq!(maximum_matching(&[]), Ok(vec![]));
        assert_eq!(maximum_matching(&[vec![], vec![]]), Ok(vec![]));
        assert_eq!(maximum_matching(&[vec![true], vec![true]]), Ok(vec![(0,0)]));
        assert!(maximum_matching(&[vec![false], vec![]]).is_err());
        assert_eq!(maximum_matching(&[vec![true,true], vec![true,false]]),
                   Ok(vec![(0,1), (1,0)]));
    }
}

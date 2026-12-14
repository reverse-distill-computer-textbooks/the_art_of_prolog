//! Least fixed point of path(X,Y) :- edge(X,Y) and
//! path(X,Z) :- path(X,Y), edge(Y,Z). No zero-length paths.
use std::collections::BTreeSet;
type Edge = (usize,usize);
fn closure(edges: &BTreeSet<Edge>) -> BTreeSet<Edge> {
    let mut known = edges.clone();
    loop {
        let mut next = known.clone();
        for &(a,b) in &known {
            for &(c,d) in edges {
                if b == c { next.insert((a,d)); }
            }
        }
        if next == known { return known; }
        known = next;
    }
}
#[cfg(test)]
fn oracle(n: usize, edges: &BTreeSet<Edge>) -> BTreeSet<Edge> {
    let mut result = BTreeSet::new();
    for start in 0..n {
        let mut stack: Vec<_> = edges.iter().filter(|&&(u,_)| u == start).map(|&(_,v)| v).collect();
        while let Some(v) = stack.pop() {
            if result.insert((start,v)) {
                stack.extend(edges.iter().filter(|&&(x,_)| x == v).map(|&(_,y)| y));
            }
        }
    }
    result
}
#[test]
fn exhaustive() {
    for mask in 0..512 {
        let edges = (0..9).filter(|&i| mask >> i & 1 != 0).map(|i| (i/3,i%3)).collect();
        assert_eq!(closure(&edges), oracle(3,&edges));
    }
}
fn main() {
    let paths = closure(&BTreeSet::from([(0,1),(1,2)]));
    let labels: Vec<_> = paths.iter().map(|(a,b)| format!("{a}>{b}")).collect();
    println!("paths={}", labels.join(","));
}

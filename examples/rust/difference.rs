//! Persistent builder plan denoting prefix ++ tail. Joining plans is O(1).
//! Plugging in the tail is a host-language analog, not Prolog unification.
use std::rc::Rc;
enum Plan<T> {
    Chunk(Vec<T>),
    Join(Rc<Plan<T>>, Rc<Plan<T>>),
}
fn chunk<T: Clone>(items: &[T]) -> Rc<Plan<T>> { Rc::new(Plan::Chunk(items.to_vec())) }
fn join<T>(left: Rc<Plan<T>>, right: Rc<Plan<T>>) -> Rc<Plan<T>> {
    Rc::new(Plan::Join(left,right))
}
fn finish<T: Clone>(plan: &Plan<T>, tail: &[T]) -> Vec<T> {
    let mut pending = vec![plan];
    let mut out = Vec::new();
    while let Some(node) = pending.pop() {
        match node {
            Plan::Chunk(items) => out.extend_from_slice(items),
            Plan::Join(left,right) => {
                pending.push(right.as_ref());
                pending.push(left.as_ref());
            }
        }
    }
    out.extend_from_slice(tail);
    out
}
#[test]
fn same_for_both_associations() {
    let chunks: [&[i32];4] = [&[], &[1], &[2,3], &[4,5,6]];
    for a in chunks { for b in chunks { for c in chunks { for tail in chunks {
        let (x,y,z) = (chunk(a),chunk(b),chunk(c));
        let expected = [a,b,c,tail].concat();
        assert_eq!(finish(&join(join(x.clone(),y.clone()),z.clone()), tail), expected);
        assert_eq!(finish(&join(x,join(y,z)), tail), expected);
    }}}}
}
fn main() {
    let plan = join(chunk(&["a","b"]),chunk(&["c"]));
    println!("result={}",finish(&plan,&["tail"]).join(","));
}

"""A persistent list builder: a plan denotes prefix ++ tail.
Composition stores a node in O(1); materialization visits the plan.
This models plugging an open tail, not Prolog variables or unification.
"""
import sys
from dataclasses import dataclass
from itertools import product

@dataclass(frozen=True)
class Chunk:
    items: tuple

@dataclass(frozen=True)
class Join:
    left: object
    right: object

def finish(plan, tail=()):
    pending = [plan]
    out = []
    while pending:
        node = pending.pop()
        if isinstance(node, Chunk):
            out.extend(node.items)
        else:
            pending.extend((node.right, node.left))
    out.extend(tail)
    return out

def test():
    chunks = [(), (1,), (2,3), (4,5,6)]
    for a,b,c,t in product(chunks, repeat=4):
        x,y,z = map(Chunk, (a,b,c))
        assert finish(Join(Join(x,y),z),t) == list(a+b+c+t)
        assert finish(Join(x,Join(y,z)),t) == list(a+b+c+t)
    print("256 fixtures, two associations each.")

if __name__ == "__main__":
    if "--test" in sys.argv:
        test()
    else:
        plan = Join(Chunk(("a","b")), Chunk(("c",)))
        print("result=" + ",".join(finish(plan, ("tail",))))

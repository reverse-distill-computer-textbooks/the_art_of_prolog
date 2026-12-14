"""Finite positive rules: path(X,Y) :- edge(X,Y).
path(X,Z) :- path(X,Y), edge(Y,Z). No zero-length paths.
"""
import sys

def closure(edges):
    edges = set(edges)
    known = set(edges)
    while True:
        new = {(a, d) for a, b in known for c, d in edges if b == c}
        if new <= known:
            return known
        known |= new

def oracle(n, edges):
    result = set()
    for start in range(n):
        stack = [v for u, v in edges if u == start]
        seen = set()
        while stack:
            v = stack.pop()
            if v not in seen:
                seen.add(v)
                stack.extend(y for x, y in edges if x == v)
        result.update((start, v) for v in seen)
    return result

def test():
    universe = [(a,b) for a in range(3) for b in range(3)]
    for mask in range(512):
        edges = {e for i,e in enumerate(universe) if mask >> i & 1}
        assert closure(edges) == oracle(3, edges)
    print("512 graph closures matched.")

if __name__ == "__main__":
    if "--test" in sys.argv:
        test()
    else:
        print("paths=" + ",".join(f"{a}>{b}" for a,b in sorted(closure([(0,1),(1,2)]))))

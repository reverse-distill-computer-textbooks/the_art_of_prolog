# Start here

An original companion to Leon Sterling and Ehud Shapiro’s *The Art of Prolog: Advanced Programming Techniques*, first edition (MIT Press, 1986, ISBN 0-262-19250-0). The [publisher’s first-edition scan](https://mitp-content-server.mit.edu/books/content/sectbyfn/books_pres_0/1407/1407.pdf?dl=1#page=6) is the seventh printing, dated 1991. The 1994 second edition reorganizes some material and is not used as the outline.

![Repeated rule application adds newly reachable pairs until no facts change](../images/closure.svg)

## Read in two passes

Open the [chapter index](../CHAPTERS.md). First describe which answers should hold. Then trace which answers the program will actually reach and in what order. Pure logic, a particular search strategy, and nonlogical operations such as input/output are different layers.

## Closure lab

For a finite directed graph, a small positive Datalog computation gives every pair connected by a path of positive length. Repeated rule application stops at a **least fixed point**. A cycle can make a vertex reachable from itself, but there is no general reflexive rule.

- [Python source](../examples/python/closure.py)
- [Rust source](../examples/rust/closure.rs)

## Difference-list lab

A builder for ordered fragments makes the unfilled tail explicit in its behavior. Compare deferring and composing fragments with repeatedly copying an existing prefix. The ports model list building; they are not implementations of Prolog unification or backtracking.

- [Python source](../examples/python/difference.py)
- [Rust source](../examples/rust/difference.rs)

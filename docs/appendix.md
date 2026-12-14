# Appendix. Working with Prolog

## A. Using a Prolog system

Start with a single file of clauses and a query whose complete answers you know. Consult the file, compare the first answer and then request alternatives. Repeat in a fresh session after changing the file so stale dynamic clauses cannot disguise a source error. Historic command and startup conventions vary; consult the manual for the runtime you are actually using.

## B. System predicate contracts

Check documented argument modes, instantiation requirements, failure versus exceptions, determinism and side effects. For example, a test of term identity and an operation that unifies two terms can both succeed on equal ground values but behave differently on variables. Test both the expected call mode and at least one unsupported call mode.

## C. Operators and reading

An operator declaration affects how text is read, not what predicate the resulting term denotes. Precedence and associativity determine the tree. Use explicit parentheses or canonical functional notation when porting examples; inspect the parsed term before assuming a rule's body has the intended grouping. Do not assume an implementation's defaults match every historical dialect.

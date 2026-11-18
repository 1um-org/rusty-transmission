# A44 DOC notes

## Item 1: OVERLOADS.tsv get_if rows
tools/overloads/overloads.py: when members of an overload set print identical signature text, the template ones are prefixed with `template<kinds>` (parameter kinds, names dropped). Rows with unique text are unchanged.
Regenerated (`python3 -I tools/overloads/overloads.py --root $MAIN --out OVERLOADS.tsv`, 301 rows before and after).
Check: `diff <(cut -f1-4 new) <(git show 0fb5bae0:OVERLOADS.tsv | cut -f1-4)` is empty (module, scope, name, ordinal identical). Changed rows (column 5 only): variant get_if 1..4:
- 1 `get_if()` -> `template<typename> get_if()`; 2 `get_if() const` -> `template<typename> get_if() const`
- 3 `get_if()` -> `template<size_t> get_if()`; 4 `get_if() const` -> `template<size_t> get_if() const`

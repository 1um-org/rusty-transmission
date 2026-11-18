# A44 DOC notes

## Item 1: OVERLOADS.tsv get_if rows
tools/overloads/overloads.py: when members of an overload set print identical signature text, the template ones are prefixed with `template<kinds>` (parameter kinds, names dropped). Rows with unique text are unchanged.
Regenerated (`python3 -I tools/overloads/overloads.py --root $MAIN --out OVERLOADS.tsv`, 301 rows before and after).
Check: `diff <(cut -f1-4 new) <(git show 0fb5bae0:OVERLOADS.tsv | cut -f1-4)` is empty (module, scope, name, ordinal identical). Changed rows (column 5 only): variant get_if 1..4:
- 1 `get_if()` -> `template<typename> get_if()`; 2 `get_if() const` -> `template<typename> get_if() const`
- 3 `get_if()` -> `template<size_t> get_if()`; 4 `get_if() const` -> `template<size_t> get_if() const`

## Item 2: RULEBOOK 1.6 Recorded forms
Added RULEBOOK.md §1.6 (after §1.5, nothing renumbered, no existing text changed): 12 lines, each citing its D- ruling (D-106 b/e/a, D-130 b/c/d, D-131, D-102 e/f/g/k, D-097, D-133 c).
Candidates found in the tree with NO ruling in DECISIONS.md, therefore not recorded as forms: R5n-4 (`if let` / let-else nullable guards vs R4.10), R5n-3 K3 (plain `+= 1` loop counters vs R4.18.3), R5a-1 C5 (tag/`let`/SAFETY order; only the D-102(e) tag-then-SAFETY part is ruled), T5l-1 and T5l-4 "Rulebook observations" (not checked against rulings). Owner may rule these.

# A44 DEV: "~50 DEV rows without a code tag"

Result: no row lacks a tag. No source edit, no inflight-A line, no tag commit.

- devcheck (base 0fb5bae0, real upstream/ in a copy root): 1765 DEV rows, 186 WITHDRAWN, 1579 active, 0 findings.
  Check c-anchor (the row's id must appear in a `[deviation: ...]` tag in the row's own file) passes for every active row. So 0 active rows have no tag. Withdrawn rows must have no tag (checked, 0 findings).
- Rows that legitimately need no tag: the 186 WITHDRAWN ids (devcheck requires the tag be absent). Category does not exempt a row: compile/test/platform/p6-* rows all need an anchor (CATS in devcheck.py); there is no CORRECTION row form.
- Stricter reading (tag on the exact line in the row's `<line>` field): 1391 of 1579 active rows miss it (script: DEV-list.py). Tags sit 0..N lines from the field (drift of 1-9 lines for 800+ rows, and 653 rows >= 10 lines; many `<line>` fields are lists or names, 15 non-numeric). The field is a locator hint, not a tag-position contract; devcheck does not enforce it. Retagging 1391 rows is not the "~50" item and would need a rule decision.
- The "~50" figure matches no definition tested (devcheck anchor: 0; exact line: 1391). Likely stale (older counts before anchors were completed).
- Deferred (held files): none. Edits: none. Checks: devcheck log ci-logs/devcheck-A44-DEV.log (0 findings, same as base; no change). fmt/diff checks moot (no diff).

Proposal for OWNER: close the item as already satisfied. If exact-line anchors are wanted, that is a new unit with a devcheck rule change first.

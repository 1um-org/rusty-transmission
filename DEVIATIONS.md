# Deviations

Append-only ledger of every change that is not a direct translation (RULEBOOK §8). Rule-mandated mappings (glue trait impls, `Default` impls, shim calls named in a rule, struct emission at class end) are not deviations.

## Entry format

One line per entry:

```
DEV <id> | <path of .rs file> | <line> | <category> | <upstream file>:<line> | <reason>
```

- `<id>`: `<module>.<NNN>`, module stem plus a three-digit counter per module.
- `<line>`: line in the `.rs` file when written (informational). The anchor is a `// [deviation: <id>]` comment directly above the changed code.
- `<category>`: exactly one of `compile`, `test`, `replaced-library`, `platform`.
- `<reason>`: one sentence: what differs from a direct translation, and why.

## Entries

<!-- append below this line; do not reorder or edit earlier entries -->

# scripts/disk-compat.sh
lines: 185 | unsafe: 0

## BUG?
- scripts/disk-compat.sh:164-165 — `rm -f` and `head -c` use hard-coded torrent and resume hashes with no existence check; if A-ref names differ, the orphan and truncated-resume cases silently test nothing (head on a missing file leaves an empty resume).
- scripts/disk-compat.sh:25 — the network name `diskcompat-net` is fixed, so two concurrent runs collide.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- scripts/disk-compat.sh:87-92,133-140,144-149 — the same "load settings.json, set keys, dump" python heredoc is written three times.
- scripts/disk-compat.sh:71 — `cleanup() { :; }` is defined and never called.

## COMPLEXITY
- scripts/disk-compat.sh:43-69 — `run_daemon`, about 5 branch points, no deep nesting.

## REWRITE?
no — Stage-based shell harness; the hard-coded hashes and the duplicated JSON edit are the items.

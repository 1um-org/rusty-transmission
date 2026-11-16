# crates/libtransmission/src/shim/small.rs
lines: 239 | unsafe: 0

## BUG?
- crates/libtransmission/src/shim/small.rs:102-110 — `FromIterator` for `UnorderedMap` calls `insert`, which overwrites the value of a duplicate key (50-57), while C++ `unordered_map` range construction keeps the first value, so duplicate input keys give a different map.
- crates/libtransmission/src/shim/small.rs:49-50 — `insert` replaces an existing value and returns the old one, but the C++ `insert` it mirrors leaves an existing entry unchanged, so a port that calls `insert` expecting C++ behaviour silently overwrites.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/shim/small.rs:160-167 — manual `match` on `position` that removes and returns a bool; `self.items.iter().position(|x| x == v).map(|i| self.items.remove(i)).is_some()` is the idiomatic form.
- crates/libtransmission/src/shim/small.rs:6-9,120-124 — hand-rolled insertion-ordered containers over `Vec`; if a dependency is acceptable, `indexmap::IndexMap`/`IndexSet` are the idiomatic equivalent with the same iteration order and O(1) lookup.

## DRY / YAGNI / KISS
- crates/libtransmission/src/shim/small.rs:50-58,60-67,69-81 — three copies of "position, then push if absent" (`insert`, `try_emplace`, `entry_or_default`); a shared private helper returning the index removes the repetition.
- crates/libtransmission/src/shim/small.rs:42-45 — `UnorderedMap::get_key_value` has no caller that I could confirm (the only `get_key_value` hit, session_test.rs:837, is on a receiver I did not identify), so it is dead unless that receiver is this type.

## COMPLEXITY
- none

## REWRITE?
no — the linear-scan containers exist to keep C++ insertion-order iteration, and the only production users (torrent_files.rs:675, serializer.rs:1534) are small; the lookups at 33-35 would only need replacing if sizes grow.

# crates/libtransmission/src/mime_types.rs lines 1278-2522
lines: 1245 | unsafe: 0

## BUG?
- crates/libtransmission/src/mime_types.rs:2433,2434 — `x_b` and `x_t` sit before `x32` (line 2435), breaking the bytewise sort that the lookup in utils.rs:1743 depends on; the table order is inherited from the upstream generator (`upstream/libtransmission/mime-types.js:33` sorts with `localeCompare`), and the C++ runtime compare is also bytewise, so upstream has the same latent miss.
- crates/libtransmission/src/mime_types.rs:2435,2436,2437,2438,2439,2440,2441 — because of the misordered entries above, lookups for `x32`, `x3d`, `x3db`, `x3dbz`, `x3dv`, `x3dvz`, `x3dz` fail under the current std `partition_point` algorithm (simulated against this table; the project toolchain may differ), so `.x3d` files get no MIME type.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/mime_types.rs:1278 — the table is a fixed-length `[mime_type_suffix; 1243]` whose count must be edited by hand on every change; a `&'static [mime_type_suffix]` slice would drop the length.

## DRY / YAGNI / KISS
- none

## COMPLEXITY
- none

## REWRITE?
no — this is a data table; the lookup miss is fixed by reordering lines 2433-2441 bytewise, not by rewriting the module.

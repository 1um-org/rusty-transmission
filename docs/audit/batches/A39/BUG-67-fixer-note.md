# BUG-67 fixer note (A39-BW)

Status: no code change. B31's BUG-07 rewrite (bandwidth.rs) made the tree Arc/Weak: `tr_bandwidth` holds `Arc<Node>`,
`Node.links_` holds `children_: Vec<Weak<Node>>` and `parent_: Weak<Node>`. A parent's drop frees nothing a child
reads; the child's `parent_` Weak fails to upgrade, so the child reads as unparented and its later drop (`Node::deparent`,
bandwidth.rs ~765) finds no parent and returns. Orphaning is therefore implicit; no Drop for the parent is needed.

Tests (new tests/bug67_regress.rs, one line in tests/mod.rs): Bug67Regress_parent_dropped_before_child_orphans_child,
Bug67Regress_grandchildren_and_siblings_survive_root_drop, Bug67Regress_orphan_can_be_reparented_and_dropped_in_any_order.
Pure Rust (no FFI, no sockets), Miri-runnable. No before/after delta (nothing to fix): the "before" log equals "after".
Run: `cargo test -p libtransmission --lib -- bandwidth bug07 Bug07 Bug67 bug67`: 11 passed (p6_bandwidth_tests 2,
bug07 3, bug07b 2, bug67 3, phase4 bandwidth 1). Logs: ci-logs/gr-A39-BUG-67-{before,after}.log.
fmt, clippy -D warnings, line-check bandwidth.rs, devcheck (0 findings): clean. Unsafe TOTAL 3365 (unchanged; no .rs source touched except tests).

No `[deviation: bandwidth.NNN]` anchor placed: no code changed. Behaviour is covered by existing bandwidth.007/.010 (Arc/Weak).
Suggested DEV row (optional, next free id bandwidth.011, no anchor needed unless the paperwork worker wants one): "a parent
dropped before its children orphans them (children's parent link no longer upgrades); upstream leaves a dangling parent_".

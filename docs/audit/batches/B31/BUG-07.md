# BUG-07 rest (B31-BW): bandwidth tree without raw pointers

Status: done (D-3750). Fixer note: docs/audit/batches/B31/BUG-07-fixer-note.md.

- `tr_bandwidth` is an `Arc<Node>` handle; parent and child links are `Weak`. A child that outlives its parent is unparented, not dangling.
- peer_io, peer_mgr and webseed pass shared `Option<&tr_bandwidth>`; no `*mut tr_bandwidth` left.
- Regression: tests/bug07b_regress.rs (before: hang on a freed-parent walk; after: pass).
- DEV bandwidth.010. No UPSTREAM_BUGS entry (Rust-port aliasing hazard).
- DEFERRED: torrent.rs:4681, :6516 and session.rs:7272 still use the `&mut` forms. Miri p6_bandwidth_tests left to the cell gate.

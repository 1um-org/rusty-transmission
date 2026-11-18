# BUG-38b (B31-BW): raw tr_buffer API removed

Status: done (D-3751). Fixer note: docs/audit/batches/B31/BUG-38b-fixer-note.md.

- Removed: BufferReader data/begin/end/to_buf, BufferWriter reserve_space and raw add, StackBuffer data. Slice API stays.
- Type-level GR: three compile_fail doctests on BufferWriter (before: all three compiled; after: rejected) plus a passing control.
- tr_buffer.rs unsafe 9 to 5. No behaviour change, no new DEV row (tr_buffer.001-.004 edited in place).

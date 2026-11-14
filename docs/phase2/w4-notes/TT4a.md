# TT4a notes: test translation of session-alt-speeds-test.cc and completion-test.cc

Outputs: `crates/libtransmission/src/tests/session_alt_speeds_test.rs` (151 lines) and `crates/libtransmission/src/tests/completion_test.rs` (508 lines). Host line check: `OK` on both (1 section each). Cargo not run. `tests/mod.rs` and modules not edited.

## Counts (upstream vs translation, source level)

| file | TEST_F | EXPECT_* | ASSERT_* |
|---|---|---|---|
| session-alt-speeds-test.cc | 3 | 15 | 3 |
| session_alt_speeds_test.rs | 3 | 15 | 3 |
| completion-test.cc | 16 | 117 | 1 |
| completion_test.rs | 16 | 117 | 1 |

Pass-list: `CompletionTest.*` 16 names and `SessionAltSpeedsTest.*` 3 names (`reference/pass-list.txt`), matching the translated test names.

## Gaps
- None. Every construct has a rulebook mapping.

## Deviations (DEVIATIONS.md, appended)
- completion_test.001 (compile): `tr_rand_obj<std::array<char, 65>>()` is replaced by a zeroed `[u8; 65]` filled by `tr_rand_buffer` inline. `tr_rand_obj<T: Default>` cannot take `[u8; 65]` (Rust arrays implement `Default` only up to 32). Same workaround as session_id.005.

## Decisions
- Session test: `SessionAltSpeedsTest` is a struct with `base: TransmissionTest`; its nested `MockMediator` is `SessionAltSpeedsTest__MockMediator` and its nested `Change` is `SessionAltSpeedsTest__MockMediator__Change`. `MockMediator`'s overrides are inherent methods, with the `tr_session_alt_speeds__Mediator` forwarding impl at the class end. `Change` has `new` (`= default`) and `new__2` (value ctor).
- Session test: `tr_session_alt_speeds::new(&mut mediator)` is the only constructor, so it is `new`. `set_active` is the one-argument-set overload (ordinal 1), as written in the Rust module.
- Session test: `time_t` is `i64` (R4.1). `tm`/`mktime` come from `libc`, with `use libc;` after the first C/C++ std header (`<ctime>`). `tm{}` is `mem::zeroed()` with a SAFETY line.
- Session test: `++n_changes` and `n_changes + 1` on `size_t` are `wrapping_add` (R4.18.3). `59min` and `1min` are `minutes(59)` and `minutes(1)` through `duration_cast::<seconds>`.
- Completion test: `TestTorrent::makeCompletion` stores its lambda as `Box<dyn FnMut>` (`'static`), so the lambda is a `move` closure over `*const TestTorrent` (the D-040 pattern) with a SAFETY line. The test mutates `dnd_pieces` while the completion is alive, so a borrow would not compile.
- Completion test: `set_blocks` takes its bitfield by value in C++ and in Rust. Where the test keeps using the bitfield, the call is `set_blocks(blocks.clone())` (R4.9).
- Completion test: `std::set` is `BTreeSet`, `std::for_each` is `iter().for_each`, `std::data`/`std::size` are `as_ptr`/`len`, `std::array<float, N>` is `[0.0f32; N]`.
- Completion test: unsigned `+ - *` on non-literal operands are `wrapping_*` (R4.18.3). Literal-only constants are plain. Comparisons and EXPECT operands are cast with `as` to the wider type (R4.18.2).
- Completion test: `for` loops are `{ init; while cond { body; inc } }` (R4.10).

## Rulebook problems
- RULEBOOK R4.8/R4.1 (no rule row): `tr_rand_obj<T: Default>` (`crates/libtransmission/src/crypto_utils.rs:301`) cannot instantiate a `char` array of 65 bytes, because Rust arrays are `Default` only up to 32. Any array above 32 needs a rule row or a helper that takes a length. Affects session_id.005 and completion_test.001.
- RULEBOOK R4.16 (no explicit row): a lambda that captures `this` and is stored in a `std::function` member is a `'static` boxed closure. The rule says `[this]` is a non-`move` closure, which does not compile when stored. The fix used here is `move` over a raw pointer, which the rule gives only for conflicting by-reference captures (D-040). One sentence in R4.16 would settle this.

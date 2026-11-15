# VR5e: verification of RF5e-1 (4f45f1b) against D-118, with evidence

Role R (verification, haiku/low). Read the code at HEAD (4f45f1b), the diff `git diff 7cb264d 4f45f1b`, and the reviews R5e-1..3. Evidence run in the container under the D-104 lock (`<scratchpad>/cargo.lock`, foreground, released after each step). No file edited except this report and ci-logs/*-p2w5-5e-final.log. No sub-agent.

## Verdicts

| File | Verdict | Wrong-behaviour | Rule-violation | Cosmetic |
|---|---|---|---|---|
| crates/libtransmission/src/tests/announcer_udp_test.rs (RF5e-1 diff) | SIGN-OFF | 0 | 0 | 0 |
| crates/libtransmission/src/tests/settings_test.rs (unchanged by RF5e-1) | REJECT (tag only): open item O1 at :879 | 0 | 1 (O1) | 0 |

## RF5e-1 diff, hunk by hunk

Diff stat: announcer_udp_test.rs 5 insertions / 73 deletions; RF5e-1-applied.md and ci-logs/ci-run-p2w5-RF5e-1.log added. settings_test.rs has no hunk in 7cb264d..4f45f1b.

- 73 deleted lines = 68 plain `//` comment lines + 4 `let response = Rc<RefCell>` lines + 1 `EXPECT_EQ!` line. Checked by script (ScratchPad dup check on old/new file, difflib): every one of the 68 is an exact repeat (after `//|` removal and indentation) of the `//|` line it follows; none is a `//|` line, a tag, or a SAFETY note; the two NOLINTNEXTLINE duplicates (old :1458, :1620) are exact repeats of their `//|` line. No `//|` or `//@` line is removed or changed.
- 4 `Rc<RefCell>` lines (old :1768, 1972, 2178, 2363; new :1703, 1906, 2111, 2295): now carry `// [deviation: test] callback capture is Rc<RefCell<>> ('static boxed FnMut)`, the same text as the tagged siblings (new :827, 933, 984, 1101, 1193, 1255, 1410, 1572). Accepted (R5e-3 1-4). Assertions unchanged.
- :654 `EXPECT_EQ!(expected.key, actual.key as i32 as u32)`: upstream :640 `static_cast<int>(actual.key)`; `tr_announce_key_t = u32` (tr_macros.rs:101), so the two casts are the identity on the value, the assertion strength is unchanged, and R4.18 rule 5 (`as` at every type change) is met. Accepted (R5e-2 :655).
- 68 comment removals: R5e-2 cosmetic (duplicated comments). Accepted.
- :96 `MessageBuffer = StackBuffer<4096, u8>` (not tagged): rule cited RULEBOOK.md:124 (R4.1 row `std::byte`→`u8`) which exactly covers it. Accepted; no tag needed.
- R5e-3 5 (`to_buf` vs `buf.data()`): not changed. Checked upstream: `buf.to_buf(std::data(arr), ...)` at the IPv4 sites (upstream :274, :293, :438...) and `reinterpret_cast<uint8_t const*>(std::data(buf))` at the dual-stack sites (:753, :836, :958...). Rust follows each site. Accepted.

## Not-applied items

- R5e-1 1 `.operator_int()` operands at settings_test.rs:645, 654, 665, 681 (no tag). Cited R4.21 conversion row `operator_<type>` (docs/rulebook/operators-macros-enums.md:22) names the method; the use at an EXPECT (implicit conversion of a `tr_diffserv_t` with no PartialEq) follows the same spelling as `error.operator_bool()` for an implicit conversion (docs/rulebook/control-types.md:34). Rule covers the form; no tag needed. Accepted. (Note: the rule row covers the name; the use-site is covered by the control-types.md precedent, not by a row of its own.)
- R5e-1 2 `auto const& actual` at settings_test.rs:878-879 kept as `let actual = &mut l[i];`: the reason is sound (`&` gives E0596 at :883, the no-key `value_if` at variant.rs:841 takes `&mut self`). But the form is NOT a rule form: upstream `auto const&` maps to `&` by the normal rules, and no rule maps a const reference to `&mut`. It is a test-only form, so it needs a `[deviation: test]` tag. Untagged: open item O1.
- R5e-3 5: see above, accepted.

## Open items

- O1 (rule-violation, minor; tag only, no code change) — crates/libtransmission/src/tests/settings_test.rs:879 — `let actual = &mut l[i];` for upstream `auto const& actual = (*l)[i]` (upstream settings-test.cc:503 pattern). Non-rule test-only form, untagged. Fix: add `// [deviation: test] upstream binds const&; the no-key value_if overload (variant.rs:841) takes &mut self`, or equivalent one-line reason. Required before settings_test.rs signs off.

## Evidence (ci-logs/*-p2w5-5e-final.log)

- fmt-p2w5-5e-final.log: `cargo fmt --all --check` rc=0.
- build-p2w5-5e-final.log: `cargo build --workspace --all-targets` Finished, rc=0.
- clippy-p2w5-5e-final.log: `cargo clippy --workspace --all-targets -- -D warnings` rc=0 (only the pre-existing manifest warning).
- line-check-p2w5-5e-final.log: 138 translated files (the `//@ upstream:` marker set, as ci-inner.sh [e]) all OK, rc=0; self-test good.rs OK, altered.rs exit 1 as expected.
- cargo-test-p2w5-5e-final.log: `cargo test --workspace` rc=0, sum of `test result` lines: 615 passed / 0 failed / 9 ignored.
- pass-compare-p2w5-5e-final.log: 43 test .cc files (the list of ci-logs/pass-compare-p2w5-BF5e.log): 439 expected / 438 passed / 0 failed / 1 missing (`TorrentsPieceSpanTest_exposesFilePieceSpan`, D-110) / 7 extra; exit 1 only for that expected missing. settings-test.cc 31/31, announcer-udp-test.cc 13/13.
- count-unsafe-p2w5-5e-final.log: MISSING 0; TOTAL unsafe=3390 SAFETY=3383 (announcer_udp_test.rs 34/34, settings_test.rs none). The 7-site gap is the same as VR5d (one SAFETY note line can cover two `unsafe` tokens); not a missing note.
- count-stubs-p2w5-5e-final.log: 2 files, 25 items (stubs/rpc_server.rs 24, stubs/rpcimpl.rs 1).

## Summary

RF5e-1 is a correct application of D-118 for announcer_udp_test.rs: every finding fixed or rule-cited, no `//|`/`//@` change, no assertion weakened, the 68 removed lines are duplicates. Open item O1 (settings_test.rs:879 untagged `&mut`) must be tagged before settings_test.rs signs off. Build, fmt, clippy, line-check, cargo test (615/0/9) and pass-compare (438/439, SettingsTest 31, AnnouncerUdpTest 13) match the expected counts.

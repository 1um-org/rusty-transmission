# RF3b-4: applied review-fix round 2 (sub-wave 3b residuals)

Role B, minimal changes. Inputs: VC3b-1.md (residuals 1-10; 11 stays per D-068(b)), VC3b-2.md Part 1, D-067, D-068. Line check: OK on all touched files. CI: `ci-logs/ci-run-p2w3-RF3b-4.log` ends `CI PASSED`; cargo test totals 451 passed, 0 failed, 9 ignored (same as 3b). Pass-compare: `ci-logs/pass-compare-p2w3-RF3b-4.txt`, 274 expected, 274 passed, 0 failed, 0 missing, 7 extra.

## VC3b-1 residuals

| # | Item | Status | Change / reason | DEV ids |
|---|---|---|---|---|
| 1 | blocklist `.bin` layout (D-067) | done | `AddressRangeMirror` (`#[repr(C)]`, `first` then `second`, `Clone, Copy, Default`) with `const _` size assertion (40). `save` builds mirrors from the tuples and writes their bytes; `ensureLoaded` reads records into the mirror and pushes `(first, second)`. Record size uses the mirror everywhere. `tr_address` was already `#[repr(C)]` with upstream field order (`type`, then `addr` union; 20 bytes). No tuple memory is reinterpreted. No test added or changed. | blocklist.022 |
| 2 | tr_dht.rs anchors | done | Anchors added for tr_dht.007-016 (none existed for these ids). | tr_dht.007-016 |
| 3 | blocklist.rs anchors | done | blocklist.010, .011, .012 | blocklist.010-012 |
| 4 | session_thread.rs anchors | done | session_thread.001-005 (001 at the two `where Self: Sized` methods). | session_thread.001-005 |
| 5 | dht_test.rs anchors | done | dht_test.001-007 (006 at the `tr_evthread_init` call). | dht_test.001-007 |
| 6 | swarm_status Rust under `//\|` lines | done | The Rust tail (`if let`, Broken/Poor/Firewalled/Good) now sits directly under its `//\|` lines. The `//\|` lines keep their order. A blank `//\|` line was moved to keep the sequence intact. Anchor tr_dht.012. | tr_dht.012 |
| 7 | R4.6 `&` form | done | `tr_pathbuf::new__2((&(...).config_dir(), &b"/dht.dat"))` and `&b"/dht.bootstrap"` in tr_dht.rs (two sites), same form as config_dir_lock.rs. | tr_dht.010 (existing) |
| 8 | dht_test static constexpr (`tr_port::from_host`) | not done | No change (D-068(d)). | dht_test gap tag kept |
| 9 | `Box<dyn FnOnce()>` DEV (D-068(c)) | done | DEV entry added; anchors at the trait decls, impls and `tr_session_thread_impl__callback`. | session_thread.011 |
| 10 | §1.1 standard tag texts | done | Lines 44-53 (pure virtual) and 64, 75 (trait member) already use the §1.1 table text verbatim. The `glue; std::apply ...` tag (old line 92) was replaced by the §1.1 `trait member; body in trait tr_session_thread at class end` text, because the glue text is not in the §1.1 table. Judgement call; the table has no glue entry. | - |
| 11 | open_files `prev + 1` (D-068(b)) | not done | Stays per D-068(b). | - |

## VC3b-2 Part 1 (watchdir)

| Item | Status | Change |
|---|---|---|
| watchdir_generic.rs duplicate tag after `#endif` | done | One duplicate `[no-equivalent: preprocessor directive]` removed. |
| watchdir_test.rs SAFETY directly above unsafe | done | `[deviation: watchdir_test.001]` moved above the SAFETY line. |
| DEV line fields (watchdir_test.003/.004/.005, watchdir_inotify.008/.009) | done | `<line>` fields updated to the current code lines. |
| watchdir.rs spacing | done | `    } }` changed to `} }` (line 78). |
| watchdir_inotify tag/SAFETY order | not done | Per D-068(a), no change. |

## Other

- DEV entries appended: blocklist.022 and session_thread.011 (replaced-library).
- Commit: `P2W3 RF3b-4: 3b residuals, blocklist .bin layout (D-067)`, pathspec including DEVIATIONS.md and the logs.

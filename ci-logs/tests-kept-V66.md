# Tests kept: G0 old (ci-p6-u0-wt + ci-p6-u0a-baseline, union) vs today (ci-B64r, code = 07a54259)

Old: 776 names (762 ok + 14 ignored). Today: 1429 names (1417 ok + 12 ignored; 47 are new libtransmission doctests, 1382 unit/integration).
Key = crate/binary (hash dropped)::test path. Raw lists: tests-kept-V66-old.txt, tests-kept-V66-new.txt.
772 of 776 old names exist today under the identical binary+path. 4 disappeared:

| old binary::test | today | commit | class | evidence |
|---|---|---|---|---|
| tr-curl-sys/link::global_init_easy_init_and_version | utils/rw24_curl_link::global_init_easy_init_and_version | fc645863 (B64 RW-24) | moved | crate tr-curl-sys removed; file git-renamed to crates/utils/tests/rw24_curl_link.rs, same assertions (header comment says so), ok in ci-B64r |
| tr-libdeflate-sys/link::gzip_round_trip | tr-libdeflate-sys/link::gzip_round_trip_compressible + ::gzip_round_trip_incompressible | 5b8c6957 (B02 BUG-53) | table case (split into 2 cases with a shared helper fn gzip_round_trip(input)) | both ok in ci-B64r |
| libtransmission/libtransmission::shim::global::tests::lazy_once_and_mutable | none | bc9a760f (A56 UNS-01 rest) | REMOVED with its subject | shim/global.rs (UnsafeGlobal) deleted; note docs/audit/batches/A56/UNS-01-rest-note.md: no user left in crates/tools. Test only exercised UnsafeGlobal. No replacement. Deliberate unsafe-cut, but a test removal |
| libtransmission/libtransmission::shim::global::tests::non_sync_payload_in_static | none | 60d5b99d (BUG-15b) then bc9a760f | REMOVED with its subject | 60d5b99d deleted the #[test] (Rc payload in static) and replaced it by a compile_fail doctest on UnsafeGlobal; that doctest went away with the file in bc9a760f. Doctest was never in G0 |

Weakened (#[test] -> #[ignore]): none found. Ignored count 14 -> 12: the two ignored
TimerTest_DISABLED_restartWithSameInterval / ...DifferentInterval now run and pass (ok) = strengthened. (The remaining 12 ignored are identical to old: Shim_ParamFixture_DISABLED_*, *_DISABLED_* gtest ports.)

Tag cross-check (git grep '#[test]'): crates/ + tools/ *.rs: 185 at port-1to1-baseline -> 577 at 07a54259 (whole tree incl. vendor/: 4390 at 07a54259). Most baseline tests are macro-generated, so G0 names (776) are the better measure. By function name, #[test] fns at the tag whose name is absent at 07a54259: gzip_round_trip (split, above), lazy_once_and_mutable, non_sync_payload_in_static. curl one persists by name (moved). No cfg-gated or ignored-only test disappeared.

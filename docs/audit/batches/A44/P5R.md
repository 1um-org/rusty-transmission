# A44 P5R (BUG-71): phase5_regress char tests expect D-1663 output on all targets

Fix: the three `Phase5Regress_clients_{blizzard_formatter,transmission_formatter,bitspirit}_char_signedness` tests no longer branch on
`c_char::MIN < 0`; they expect the unsigned output (`Blizzard Downloader 255129`, `Transmission x.1.0 (Dev)`, `BitSpirit 144`) on every
target (D-1663, BUG-45). Inputs and arm64 assertions unchanged; `signed_char()` removed; header comment cites D-1663. No library code touched.

Evidence (base 0fb5bae0, same commit as branch A44-CHAR):
- amd64 before: 3 FAILED, 26 passed (other tests of the filter) - `ci-logs/test-A44-CHAR-amd64.log` on branch A44-CHAR (commit 6b53024c).
- amd64 after (linux/amd64 emulated, throwaway `FROM rust:1.100.0-trixie` + apt build deps, `uname -m` x86_64): 3 passed - `ci-logs/gr-A44-P5R-amd64-after.log`.
- arm64 after (dev image, `cargo test -p libtransmission --lib phase5_regress`): 3 passed - `ci-logs/gr-A44-P5R-arm64-after.log`.
Throwaway image, containers, build dirs removed.

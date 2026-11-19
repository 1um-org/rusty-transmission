# HK-23: save the input of a C++ reference crash (GPe)

Changed file: `scripts/difftest-peer.sh` only. Not needed: `difftest-peer.rs`, `session_modes.rs`.
The crash/hang detection lives in `tools/difftest/run_driver.py` (not changed, not an allowed file): it writes `STATUS CRASH <why>` for the record. The script reads those records.

## Where inputs come from
`tools/difftest/gen_corpus_peer.py --seed S --count N --session-count M` writes one file per case to `target/difftest-peer/corpus/<mode>/<NNNNN_...>.bin` (default seed 20261115, deterministic: same arguments give the same bytes). Both drivers are run on those files in batches (`run_driver.py --batch`; msgs/handshake 100 per process, others 500).

## What is saved
After the C++ run, for every `STATUS CRASH` record in `target/difftest-peer/out/<mode>.cpp.out`, the script copies the corpus file to `target/difftest-peer-crashes/<mode>/<name>` (outside the corpus, which is wiped on every run) plus `<name>.txt` (mode, case, seed, cpp_status such as `signal=11`/`exit=N`/`timeout=Ns`, corpus path, replay command), and prints `C++ CRASH SAVED: <path> (<status>, seed S); replay: ...` and `C++ crashes saved: N` in the log.
Caveat (existing behaviour, documented in the .txt): a crashed batch loses its buffered stdout, so run_driver.py blames every unfinished record of the batch; replay tells which one is the culprit.

## Replay
`scripts/difftest-peer.sh --replay <saved-file> [--no-build]` (mode from the file's directory, or `--modes <mode>`; file must be under the repo root): runs the C++ reference and the Rust driver (release) on that one file, prints each one's records and `exit status: N` (139 = SEGV).
Needs `target/difftest-peer/cpp-driver-peer` and `target/linux-u9b/release/difftest-peer` (a previous run, or without `--no-build`).

## Evidence
- Forced crash (temporary wrapper `target/difftest-peer/cpp-driver-peer`: kill -SEGV on any input `*/00007_*`, in ignored target/, restored afterwards; nothing in git): `ci-logs/difftest-forced-crash-B74-D-2.log`: compact and msgs crashes counted (8 each, as before), 16 inputs saved, paths printed. `ci-logs/difftest-replay-B74-D-3.log`: replay of msgs/00007_s7_f24.bin gives C++ exit status 139, Rust exit 0; replay of an innocent batch member (00006_s6_f0) gives exit 0 for both.
- Small run no crash: `ci-logs/difftest-peer-small-B74-D-1.log` (`C++ crashes saved: 0`).
- Full run, release: `ci-logs/difftest-peer-B74-D-4.log`: per-mode summary rows identical to `ci-logs/difftest-peer-B72.log` (diff empty), cpp_crash 0 in all modes, `C++ crashes saved: 0`. Load (1-min) before/after: see uptime lines at the top and end of that log (about 9 and 9 at the end).

## Test-change table (D-697)
No existing test line changed.

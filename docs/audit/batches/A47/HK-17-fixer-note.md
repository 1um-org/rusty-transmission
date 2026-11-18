# HK-17 fixer note
New `scripts/amd64-tests.sh` (no other file). Throwaway amd64 rust:1.100.0-trixie image + apt deps (+locales), `uname -m` check, CARGO_TARGET_DIR target/linux-amd64, `--no-fail-fast`, summed counts, optional GDC_LOCK around the build, image/container removed on exit.
Run on port 9967d738 (copy root): PASS passed=1202 failed=0 ignored=12 binaries=61 (`ci-logs/hk17-A47-HK17-run.log`).
Difference from the expected 1204: `Subprocess_SubprocessTest_SpawnAsyncCwdMissing_0` and `..._SpawnAsyncMissingExec_0` FAIL under qemu-user (first run: 1065+2 failed in lib; exec failure of the child is not reported by the emulated vfork/posix_spawn, tr_spawn_async returns Ok). Skipped by default in the script; `NOSKIP=1` runs them. Emulation artifact, not triaged as a port bug (native arm64 passes them).
No unsafe counts affected (script only).

#!/usr/bin/env python3
"""HK-39 self-test for tools/gen-mods/gen_mods.py --check (the CI pre-check step [0]).

Builds a scratch root (gen_mods.py, LEDGER.csv, empty stubs named like the real modules, the real generated lib.rs and
tests/mod.rs), then checks: the current files pass (rc 0); a stale lib.rs line fails (rc 1); a stale tests/mod.rs line
fails (rc 1); a test file with no `pub mod` line fails (rc 1). Run: python3 -I scripts/tests/gen-mods-selftest.py
rc 0 = all pass, rc 1 = a check failed. Scratch dir: under $TMPDIR (default: the system temp dir), removed at the end."""
import os, shutil, subprocess, sys, tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
CRATE = Path("crates/libtransmission/src")


def main():
    tmp = Path(tempfile.mkdtemp(prefix="gen-mods-selftest."))
    fails = []
    try:
        (tmp / "tools/gen-mods").mkdir(parents=True)
        shutil.copy(ROOT / "tools/gen-mods/gen_mods.py", tmp / "tools/gen-mods/gen_mods.py")
        shutil.copy(ROOT / "LEDGER.csv", tmp / "LEDGER.csv")
        src, tests = tmp / CRATE, tmp / CRATE / "tests"
        tests.mkdir(parents=True)
        for p in (ROOT / CRATE).glob("*.rs"):
            (src / p.name).write_text("")
        for p in (ROOT / CRATE / "tests").glob("*.rs"):
            (tests / p.name).write_text("")
        shutil.copy(ROOT / CRATE / "lib.rs", src / "lib.rs")
        shutil.copy(ROOT / CRATE / "tests/mod.rs", tests / "mod.rs")

        def check():
            r = subprocess.run([sys.executable, "-I", str(tmp / "tools/gen-mods/gen_mods.py"), "--check"],
                               capture_output=True, text=True)
            return r.returncode

        def expect(msg, got, want):
            ok = got == want
            print(("PASS " if ok else "FAIL ") + f"{msg} (rc {got}, want {want})")
            if not ok:
                fails.append(msg)

        expect("current fixture passes", check(), 0)

        lib = (src / "lib.rs").read_text()
        (src / "lib.rs").write_text(lib.replace("pub mod error;\n", "", 1))
        expect("stale lib.rs line (pub mod error; removed) fails", check(), 1)
        (src / "lib.rs").write_text(lib)

        mod = (tests / "mod.rs").read_text()
        line = next(l for l in mod.splitlines(keepends=True) if l.startswith("pub mod "))
        (tests / "mod.rs").write_text(mod.replace(line, "", 1))
        expect("stale tests/mod.rs line (" + line.strip() + " removed) fails", check(), 1)
        (tests / "mod.rs").write_text(mod)
        expect("restored fixture passes again", check(), 0)

        (tests / "zz_new_test.rs").write_text("")
        expect("new test file without a pub mod line fails", check(), 1)

        # OWNER ruling: the private set is emitted as `mod`, never `pub mod`.
        sys.path.insert(0, str(tmp / "tools/gen-mods"))
        import gen_mods
        blk = gen_mods.gen_lib(["rpc_conn", "rpc_http", "error"])
        ok = ("\nmod rpc_conn;\n" in blk and "\nmod rpc_http;\n" in blk and "pub mod rpc_conn;" not in blk
              and "pub mod rpc_http;" not in blk and "\npub mod error;\n" in blk)
        expect("private set (rpc_conn, rpc_http) emitted as private mod", 0 if ok else 1, 0)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    print("FAILED: " + ", ".join(fails) if fails else "all passed")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())

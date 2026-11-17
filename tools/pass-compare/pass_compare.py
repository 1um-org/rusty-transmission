#!/usr/bin/env python3 -I
# Usage:
#   python3 -I tools/pass-compare/pass_compare.py --cargo-log LOG tests/libtransmission/bitfield-test.cc [more.cc ...]
#       [--pass-list reference/pass-list.txt] [--upstream upstream] [--verbose]
#   python3 -I tools/pass-compare/pass_compare.py --self-test
#   --ctest (D-143, BF5m): also check the `ctest-script:<name>` keys of the pass list: each needs a passing Rust
#       test fn named <name> with every `-` and `.` replaced by `_` (any module path) in the cargo log; reported as
#       its own `ctest-script` line and total. Without --ctest those keys are ignored (earlier invocations unchanged).
# LOG is the output of `cargo test -p libtransmission ... -- --test-threads=1` (lines
# `test tests::<mod>::<Fn> ... ok|FAILED|ignored`). For each upstream test file, the gtest cases
# it defines (TEST/TEST_F/TEST_P/INSTANTIATE_TEST_SUITE_P, `using X = ...` aliases) are looked up in
# the pass list (`<binary>:Suite.name` or `<binary>:Prefix/Suite.name/param`) and mapped to Rust
# names (RULEBOOK 9.1/9.4): `Suite_name`; parameterised `Prefix_Suite_name_<index>`, compared by
# count per Prefix/Suite/name. `ignored` counts as failed. Prints expected/passed/failed/missing/
# extra-in-Rust per file and a total. Exit 0 only if every expected case passed.
import argparse, os, re, sys, tempfile


def strip_comments(s):
    s = re.sub(r"/\*.*?\*/", " ", s, flags=re.S)
    return re.sub(r"//[^\n]*", "", s)


def parse_cc(path):
    s = strip_comments(open(path, encoding="utf-8", errors="replace").read())
    tests = set()      # (suite, name) for TEST / TEST_F
    tp = set()         # (suite, name) for TEST_P
    inst = set()       # (prefix, suite)
    for m in re.finditer(r"\bTEST(_F|_P)?\s*\(\s*(\w+)\s*,\s*(\w+)\s*\)", s):
        (tp if m.group(1) == "_P" else tests).add((m.group(2), m.group(3)))
    for m in re.finditer(r"\bINSTANTIATE_TEST_SUITE_P\s*\(\s*(\w*)\s*,\s*(\w+)", s):
        inst.add((m.group(1), m.group(2)))
    aliases = set(m.group(1) for m in re.finditer(r"\busing\s+(\w+)\s*=", s))
    return tests, tp, inst, aliases


def load_pass_list(path):
    plain = set(); param = {}
    for line in open(path):
        line = line.strip()
        if not line or ":" not in line: continue
        binary, case = line.split(":", 1)
        if binary.startswith("ctest-script"): continue
        m = re.fullmatch(r"([^/]+)/(\w+)\.(\w+)/.+", case)
        if m:
            k = (m.group(1), m.group(2), m.group(3)); param[k] = param.get(k, 0) + 1
            continue
        m = re.fullmatch(r"(\w+)\.(\w+)", case)
        if m: plain.add((m.group(1), m.group(2)))
    return plain, param


def load_log(path):
    res = []  # (module, fn, status)
    for line in open(path, errors="replace"):
        m = re.match(r"test\s+(\S+)\s+\.\.\.\s+(ok|FAILED|ignored)", line)
        if not m: continue
        parts = m.group(1).split("::")
        res.append(("::".join(parts[:-1]), parts[-1], m.group(2)))
    return res


def load_ctest_keys(path):
    keys = []
    for line in open(path):
        line = line.strip()
        if line.startswith("ctest-script:"): keys.append(line.split(":", 1)[1])
    return keys


def ctest_fn(name):
    return name.replace("-", "_").replace(".", "_")


def run_ctest(passlist, logpath, verbose):
    keys = load_ctest_keys(passlist)
    log = load_log(logpath)
    p = fl = ms = 0
    detail = []
    for k in keys:
        st = [r[2] for r in log if r[1] == ctest_fn(k)]
        if not st: ms += 1; detail.append("missing  " + k)
        elif st and all(x == "ok" for x in st): p += 1
        else: fl += 1; detail.append("FAILED   " + k)
    print("%-48s %8d %6d %6d %7d" % ("ctest-script (TOTAL)", len(keys), p, fl, ms))
    if verbose or fl or ms:
        for d in detail: print("    " + d)
    return 0 if p == len(keys) else 1


def compare(testfile, upstream, plain, param, log, verbose=False):
    tests, tp, inst, aliases = parse_cc(os.path.join(upstream, testfile))
    stem = os.path.splitext(os.path.basename(testfile))[0].replace("-", "_")
    modtail = "tests::" + stem
    mods = [r for r in log if r[0] == modtail or r[0].endswith("::" + modtail) or (r[0] + "::").startswith(modtail + "::")]  # nested C++ namespaces are submodules (rpc-test.cc free_space_test)
    pool = mods  # no whole-log fallback: a same-named fn in another module is not this file's pass
    by_fn = {}
    for mod, fn, st in pool: by_fn.setdefault(fn, []).append(st)
    used = set()
    exp = passed = failed = missing = 0
    detail = []
    for (s, n) in sorted(tests):
        if (s, n) not in plain: continue
        exp += 1; fn = "%s_%s" % (s, n); used.add(fn)
        st = by_fn.get(fn)
        if not st: missing += 1; detail.append("missing  " + fn)
        elif st and all(x == "ok" for x in st): passed += 1
        else: failed += 1; detail.append("FAILED   " + fn)
    for (p, s) in sorted(inst):
        for (ts, n) in sorted(tp):
            if ts != s: continue
            e = param.get((p, s, n), 0)
            if not e: continue
            exp += e
            ok = bad = 0; rx = re.compile(r"%s_%s_%s_(\d+)$" % (re.escape(p), re.escape(s), re.escape(n)))
            for fn, sts in by_fn.items():
                if rx.match(fn):
                    used.add(fn)
                    for st in sts:
                        if st == "ok": ok += 1
                        else: bad += 1
            pk = min(ok, e); passed += pk
            fl = min(bad, e - pk); failed += fl
            ms = e - pk - fl; missing += ms
            if fl or ms: detail.append("param    %s/%s.%s expected %d ok %d failed %d" % (p, s, n, e, ok, bad))
    extra = 0
    if mods:
        for mod, fn, st in mods:
            if fn not in used: extra += 1; detail.append("extra    " + fn)
        # surplus parameter instances beyond the expected count
        # (already excluded from `used` accounting; counted via ok+bad > expected)
    return exp, passed, failed, missing, extra, detail, bool(mods)


def run(files, passlist, upstream, logpath, verbose):
    plain, param = load_pass_list(passlist)
    log = load_log(logpath)
    T = [0] * 5; allok = True
    print("%-48s %8s %6s %6s %7s %6s" % ("file", "expected", "passed", "failed", "missing", "extra"))
    for f in files:
        e, p, fl, ms, ex, detail, found = compare(f, upstream, plain, param, log)
        print("%-48s %8d %6d %6d %7d %6d%s" % (f, e, p, fl, ms, ex, "" if found else "  (no tests::%s in log)" % os.path.splitext(os.path.basename(f))[0].replace("-", "_")))
        if verbose or fl or ms:
            for d in detail: print("    " + d)
        for k, v in enumerate((e, p, fl, ms, ex)): T[k] += v
        allok &= (p == e)
    print("%-48s %8d %6d %6d %7d %6d" % ("TOTAL", *T))
    return 0 if allok else 1


def self_test():
    d = tempfile.mkdtemp()
    os.makedirs(os.path.join(d, "up/tests"))
    open(os.path.join(d, "up/tests/x-test.cc"), "w").write("""
using RandTest = ::testing::TestWithParam<size_t>;
TEST(Foo, a) {}
TEST_F(Fix, b) {}   // not in pass list for this fabricated run? it is, see below
TEST(Foo, c) {}
TEST_P(RandTest, rb) {}
INSTANTIATE_TEST_SUITE_P(Crypto, RandTest, ::testing::Values(1, 2, 3));
// TEST(Foo, commented) {}
""")
    open(os.path.join(d, "pl.txt"), "w").write("\n".join([
        "libtransmission-test:Foo.a", "libtransmission-test:Fix.b", "libtransmission-test:Foo.c",
        "libtransmission-test:Crypto/RandTest.rb/1", "libtransmission-test:Crypto/RandTest.rb/2",
        "libtransmission-test:Crypto/RandTest.rb/3", "ctest-script:zzz", "libtransmission-test:Other.q"]) + "\n")
    open(os.path.join(d, "log.txt"), "w").write("\n".join([
        "running 7 tests", "test tests::x_test::Foo_a ... ok", "test tests::x_test::Fix_b ... FAILED",
        "test tests::x_test::Crypto_RandTest_rb_0 ... ok", "test tests::x_test::Crypto_RandTest_rb_1 ... ok",
        "test tests::x_test::Foo_extra ... ok", "test tests::other::Other_q ... ok"]) + "\n")
    plain, param = load_pass_list(os.path.join(d, "pl.txt"))
    log = load_log(os.path.join(d, "log.txt"))
    e, p, f, m, x, _, _ = compare("tests/x-test.cc", os.path.join(d, "up"), plain, param, log)
    assert (e, p, f, m, x) == (6, 3, 1, 2, 1), (e, p, f, m, x)
    rc = run(["tests/x-test.cc"], os.path.join(d, "pl.txt"), os.path.join(d, "up"), os.path.join(d, "log.txt"), False)
    assert rc == 1
    rc = run_ctest(os.path.join(d, "pl.txt"), os.path.join(d, "log.txt"), False)
    assert rc == 1  # ctest-script:zzz is missing from the log
    open(os.path.join(d, "log2.txt"), "a").write("test zzz ... ok\n")
    assert run_ctest(os.path.join(d, "pl.txt"), os.path.join(d, "log2.txt"), False) == 0
    assert ctest_fn("transmission-show-bitcomet-path.utf8") == "transmission_show_bitcomet_path_utf8"
    open(os.path.join(d, "log3.txt"), "w").write("test zzz ... FAILED\n")
    assert run_ctest(os.path.join(d, "pl.txt"), os.path.join(d, "log3.txt"), False) == 1
    print("self-test OK")
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cargo-log"); ap.add_argument("--pass-list")
    ap.add_argument("--upstream"); ap.add_argument("--verbose", action="store_true")
    ap.add_argument("--ctest", action="store_true")
    ap.add_argument("--self-test", action="store_true"); ap.add_argument("files", nargs="*")
    a = ap.parse_args()
    if a.self_test: return self_test()
    root = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    if not a.cargo_log or not (a.files or a.ctest): ap.error("need --cargo-log and at least one test file (or --ctest)")
    pl = a.pass_list or os.path.join(root, "reference/pass-list.txt")
    rc = 0
    if a.files: rc = run(a.files, pl, a.upstream or os.path.join(root, "upstream"), a.cargo_log, a.verbose)
    if a.ctest: rc |= run_ctest(pl, a.cargo_log, a.verbose)
    return rc


if __name__ == "__main__":
    sys.exit(main())

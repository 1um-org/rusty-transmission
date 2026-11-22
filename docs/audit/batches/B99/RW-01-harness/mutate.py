#!/usr/bin/env python3
# RW-01 mutation runner: applies each mutation to tr_strbuf.rs, runs the strbuf tests through the
# isolation harness in the Linux container (scripts/dev.sh), records failing tests, restores the file
# with `git checkout -- <file>`.
import subprocess, sys, re, json
WT = "/Users/amartins/Desktop/1um/rusty-transmission/target/wt/B99-RW01"
F = "crates/libtransmission/src/tr_strbuf.rs"
OUT = sys.argv[1]

M = [
 ("M1", "append: extend without popping the NUL first",
  [("        // [deviation: tr_strbuf.015]\n        self.buf.pop();\n", "        // [deviation: tr_strbuf.015]\n", 1)]),
 ("M2", "append: no push(0) after extend",
  [("        self.buf.extend_from_slice(args);\n//|         ensure_sz();\n        self.buf.push(0);\n", "        self.buf.extend_from_slice(args);\n//|         ensure_sz();\n", 1)]),
 ("M3", "clear: buf.clear() without push(0)",
  [("        self.buf.clear();\n//|         ensure_sz();\n        self.buf.push(0);\n", "        self.buf.clear();\n//|         ensure_sz();\n", 1)]),
 ("M4", "resize: off by one (resize(n + 1, 0) before the NUL)",
  [("self.buf.resize(n, 0);", "self.buf.resize(n + 1, 0);", 1)]),
 ("M5", "popdir: in-place branch resize(parent.len() + 1)",
  [("self.resize(parent.len());", "self.resize(parent.len() + 1);", 1)]),
 ("M6", "popdir: returns !changed",
  [("\n        return changed;\n", "\n        return !changed;\n", 1)]),
 ("M7", "Default as the derived form (empty Vec, no NUL)",
  [("fn default() -> Self { Self::new() }", "fn default() -> Self { Self { buf: Vec::new() } }", 1)]),
 ("M8", "move (new_move, operator_move_assign) as mem::replace(src, src.clone()): moved-from not empty",
  [("return std::mem::take(other);", "return std::mem::replace(other, other.clone());", 1),
   ("*self = std::mem::take(other);", "*self = std::mem::replace(other, other.clone());", 1)]),
 ("M9", "c_str over &buf[..size()] (NUL excluded)",
  [("CStr::from_bytes_until_nul(&self.buf)", "CStr::from_bytes_until_nul(&self.buf[..self.size()])", 1)]),
 ("M10", "c_str with from_bytes_with_nul(..).unwrap_or_default()",
  [("CStr::from_bytes_until_nul(&self.buf)", "CStr::from_bytes_with_nul(&self.buf)", 1)]),
 ("M11", "append: grow_to not counting the NUL (grow_to(size + len))",
  [("self.grow_to(self.buf.len() + args.len());", "self.grow_to(self.buf.len() - 1 + args.len());", 1)]),
 ("M12", "grow_to takes the heap branch on every growth",
  [("if total > N && self.buf.len() <= N && self.buf.capacity() <= N {", "if total > self.buf.len() {", 1)]),
 ("M13a", "append_all iterates the parts in reverse",
  [("for part in parts {", "for part in parts.iter().rev() {", 1)]),
 ("M13b", "append_all skips the first part",
  [("for part in parts {", "for part in parts.iter().skip(1) {", 1)]),
 ("M14", "assign does not clear first",
  [("//|         clear();\n        self.clear();\n", "//|         clear();\n", 1)]),
 ("M15", "kept accessors at/at__2/operator_index/operator_index__2 bound pos < size()",
  [("assert!(pos <= self.size());", "assert!(pos < self.size());", 4)]),
 ("M16", "Clone as Self { buf: self.sv().to_vec() } (no NUL)",
  [("return Self::from_parts(&[self]);", "return Self { buf: self.sv().to_vec() };", 1)]),
 ("M17", "Display over buf (prints the NUL)",
  [("B(self.sv())", "B(&self.buf)", 1)]),
 ("M18", "Deref over &buf (NUL included)",
  [("fn deref(&self) -> &[u8] { self.sv() }", "fn deref(&self) -> &[u8] { &self.buf }", 1)]),
 ("M19", "AsRef over &buf (NUL included)",
  [("fn as_ref(&self) -> &[u8] { self.sv() }", "fn as_ref(&self) -> &[u8] { &self.buf }", 1)]),
 ("M20", "c_str as from_bytes_until_nul(..).unwrap()",
  [(".unwrap_or_default();", ".unwrap();", 1)]),
]

def run_tests():
    # cargo clean -p first: mtime-based fingerprints across the bind mount missed some edits (stale binaries).
    cmd = [WT + "/scripts/dev.sh", "env", "CARGO_TARGET_DIR=/w/target/rw01-harness/target", "sh", "-c",
           "cargo clean --offline -p rw01-harness --manifest-path target/rw01-harness/Cargo.toml 2>/dev/null; "
           "timeout 300 cargo test --offline --manifest-path target/rw01-harness/Cargo.toml -- --test-threads=1"]
    p = subprocess.run(cmd, cwd=WT, stdin=subprocess.DEVNULL, capture_output=True, text=True)
    return p.returncode, p.stdout + p.stderr

def restore():
    subprocess.run(["git", "checkout", "--", F], cwd=WT, check=True)

results = []
orig = open(f"{WT}/{F}").read()
for mid, desc, edits in M:
    s = orig
    ok = True
    for old, new, n in edits:
        if s.count(old) != n:
            ok = False
            break
        s = s.replace(old, new)
    if not ok:
        results.append({"id": mid, "desc": desc, "status": "NOT APPLIED (anchor text not found)", "failed": [], "result": ""})
        continue
    open(f"{WT}/{F}", "w").write(s)
    try:
        rc, out = run_tests()
    finally:
        restore()
    failed = re.findall(r"^test (\S+) \.\.\. FAILED", out, re.M)
    res = re.findall(r"^test result: .*$", out, re.M)
    comp_err = "error[" in out or "error:" in out and not res
    if failed:
        status = "KILLED"
    elif comp_err:
        status = "KILLED (compile error)"
    else:
        status = "SURVIVED"
    results.append({"id": mid, "desc": desc, "status": status, "rc": rc,
                    "failed": [f.replace("tests::strbuf_test::", "") for f in failed],
                    "result": res[0] if res else out.strip().splitlines()[-1] if out.strip() else ""})
    print(mid, status, len(failed), flush=True)

# sanity: unmutated
rc, out = run_tests()
res = re.findall(r"^test result: .*$", out, re.M)
results.append({"id": "baseline", "desc": "unmutated new code", "status": "rc=%d" % rc, "failed": [], "result": res[0] if res else ""})
json.dump(results, open(OUT, "w"), indent=1)
print("done")

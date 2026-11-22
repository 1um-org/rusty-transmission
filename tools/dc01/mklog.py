#!/usr/bin/env python3
"""Write docs/audit/dead-code-removal-log.md from the dc01.py outputs.
Usage: python3 -I tools/dc01/mklog.py <outdir> <port-commit> > docs/audit/dead-code-removal-log.md
(<outdir> holds dc01-table.tsv, dc01-probe.tsv, dc01-review.tsv, dc01-stats.txt written by dc01.py.)"""
import sys, re
from collections import Counter
from pathlib import Path

out, base = Path(sys.argv[1]), sys.argv[2]
probe = [l.split("\t") for l in (out / "dc01-probe.tsv").read_text().splitlines()]
rows = [dict(crate=r[0], kind=r[1], item=r[2], file=r[3], line=int(r[4]), tests=r[5], res=r[6] if len(r) > 6 else "") for r in probe]
ctx = {}
for l in (out / "dc01-table.tsv").read_text().splitlines():
    f = l.split("\t")
    ctx[(f[3], int(f[4]), f[2])] = f[6]
for r in rows:
    r["ctx"] = ctx.get((r["file"], r["line"], r["item"]), "")
review = [l.split("\t") for l in (out / "dc01-review.tsv").read_text().splitlines()]
stats = (out / "dc01-stats.txt").read_text().strip()
rows.sort(key=lambda r: (r["crate"], r["file"], r["line"]))
revnames = {t[1].split("::")[-1] for t in review if t[2] == "compiler-confirmed"}
state = Counter()
for r in rows:
    s = r["res"]
    r["state"] = "confirmed" if s == "confirmed" else ("put back" if s.startswith("put back") else "not probed")
    state[r["state"]] += 1
crates = Counter(r["crate"] for r in rows)
rev_ok = [t for t in review if t[2] == "compiler-confirmed"]
rev_no = [t for t in review if t[2].startswith("NOT")]
comp_rev = sum(1 for r in rows if r["item"] in revnames)
p = print
p(f"# Dead-code removal log (DC-01 -> DC-02..DC-04)\n")
p(f"**PRELIMINARY (B99, port {base}): refreshed at the DC step after the RS units.** Nothing in this log has been removed; the commit column stays empty until DC-02/DC-03.\n")
p("Rerun: `tools/dc01/dc01.py` (see its header), then `tools/dc01/mklog.py`. Raw rustc output: `docs/audit/batches/B99/DC-01-rustc.txt`.\n")
p("## Method\n")
p("- Scratch copy of `port` (detached worktree, never committed): `allow(dead_code)` lifted in every crate (libtransmission `lib.rs` through `tools/gen-mods/gen_mods.py`), then every `pub` item, field and `pub use` re-export of libtransmission, daemon and utils turned into `pub(crate)` (`pub mod` and glob re-exports stay). `cargo check --workspace --keep-going` was repeated, and every item a downstream crate (daemon, utils bins, difftest, `subprocess-test`) names was set back to `pub`, until no privacy error was left. A `pub use` re-export is therefore not a use (PD-3): only an item that a downstream crate names itself stays public. FFI/`#[no_mangle]` exports count as uses (rustc does not report them).")
p("- The final non-test `cargo build --workspace` (no cfg(test)) gave the `dead_code` warnings below; every item here has no use in the non-test build of any binary or library crate.")
p(f"- {stats}.")
p("- Restoration is conservative: it names items by their compiler messages, and for glob-import failures it restores every definition of that name. Items kept `pub` that way are live roots for rustc, so the table is a lower bound: more dead code may be found at the DC step once the RS units have removed such roots.")
p("- Double check by deletion: all deletable candidates (fn, method, associated const, const, static, type alias, trait with its impls) were deleted at once in the scratch copy, together with `use` lines that only named a deleted item, and the workspace was checked. A deletion that broke the build was put back (by the name in the error) and the rest rebuilt until clean (4 rounds). This covers generic impls (`impl<'a, T> ...`), trait impls and `impl Trait for` methods; the `context` of each row shows the enclosing impl.")
p("- `tests refs` = word occurrences of the item name in test code (tests/ dirs, `*_test.rs`, `test_fixtures.rs`; `//` lines excluded). It is a hint to tell TEST-ONLY (>0) from no-caller (0); common names (`new`, `get`) overcount. DC-02 lists the tests exactly.\n")
p("## Summary\n")
p(f"- Compiler candidates: {len(rows)} (libtransmission {crates['libtransmission']}, daemon {crates.get('daemon', 0)}, utils {crates.get('utils', 0)}, tool crates difftest/difftest-lib {crates.get('difftest', 0) + crates.get('difftest-lib', 0)}: tools are not narrowed, their findings are DC-04 input).")
p(f"- Deletion check: {state['confirmed']} confirmed by deletion, {state['put back']} put back (deleting them broke the build: not candidates until resolved), {state['not probed']} not auto-probed (struct, enum, variant, field: need hand deletion with their impls and initialisers).")
kinds = Counter(r["kind"] for r in rows)
conf = [r for r in rows if r["state"] == "confirmed"]
gen = sum(1 for r in conf if re.match(r"(unsafe )?impl\s*<", r["ctx"]))
trt = sum(1 for r in conf if re.search(r"\bfor\b", r["ctx"]))
tdef = sum(1 for r in conf if r["ctx"].startswith("trait"))
p(f"- Of the {len(conf)} confirmed by deletion: {gen} are methods in generic impls (`impl<...>`), {trt} in trait impls (`impl Trait for`), {tdef} in trait definitions, the rest free functions, inherent methods, consts, statics and type aliases. rustc never reports methods inside trait impls (they are used through the trait), so trait cases are covered by the {sum(1 for r in rows if r['kind'] == 'trait')} dead traits, each deleted together with all its `impl Trait for` blocks.")
p("- By kind: " + ", ".join(f"{k} {v}" for k, v in sorted(kinds.items())) + ".")
p(f"- With test references (TEST-ONLY by the hint) {sum(1 for r in rows if r['tests'] != '0')}, without any test reference (no caller at all) {sum(1 for r in rows if r['tests'] == '0')}.")
p(f"- Reviewer lists (TEST-ONLY and no-caller sections of `docs/audit/review/*.md`): {len(review)} names that are current item definitions; {len(rev_ok)} confirmed by the compiler ({comp_rev} compiler rows match them), {len(rev_no)} NOT confirmed (below). Compiler-only rows (not named by any reviewer): {len(rows) - comp_rev}. Reviewer names are matched by last path segment (qualified `Type::name` must also match the impl or file), so noise names such as `main`, `None`, `reset`, `benc` appear among the unconfirmed ones.\n")
p("Per file counts by crate are in the table (sorted by crate, file, line).\n")
p("## Reviewer-list items the compiler did NOT confirm\n")
p("These are not removal candidates until the DC step re-derives them. Reasons: *kept pub* = a downstream crate (or the conservative name match) uses or names it; *narrowed and still not reported* = reached from a live root in the non-test build (many were TEST-ONLY by the reviewers' scan but are reached through a non-test caller that is itself live, or the reviewer scan used the `transmission.rs` re-export as the only definition).\n")
p("| area | reviewer name | evidence |\n|---|---|---|")
for t in rev_no:
    p(f"| {t[0]} | `{t[1]}` | {t[3]} |")
p("\n## Candidates\n")
p("| item | file:line | evidence | production callers (must be 0) | tests removed or adapted | commit |\n|---|---|---|---|---|---|")
for r in rows:
    ctx = ""
    ev = "rustc dead_code, non-test build, pub->pub(crate)"
    if r["state"] == "confirmed":
        ev += "; deletion check: confirmed"
    elif r["state"] == "put back":
        ev += "; deletion check FAILED (" + r["res"][10:80].replace("|", "/") + "), not a candidate yet"
    else:
        ev += f"; not auto-probed ({r['kind']})"
    callers = "0 (rustc)" if r["state"] != "put back" else "0 (rustc), but deletion broke the build"
    tests = "test refs: " + r["tests"] + " (listed at DC-02)" if r["tests"] != "0" else "none"
    p(f"| `{r['item']}` ({r['kind']}, {r['crate']}) | {r['file'].replace('crates/', '')}:{r['line']} | {ev} | {callers} | {tests} | |")

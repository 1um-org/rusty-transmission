#!/usr/bin/env python3
"""Upstream watch: list what changed in the C++ upstream between two refs and
map each changed hunk onto the Rust lines that translate it.

Rust files carry markers. A line "//@ upstream: <upstream path>" starts a
section; each "//|" line inside that section is the next original upstream
line (the N-th "//|" is line N of the --from version). LEDGER.csv maps each
upstream path to its Rust file.

Rewritten modules: when a LEDGER-ed rs_path has no section for the upstream
path (the markers were dropped by a rewrite), the hunks are mapped against the
1:1 text of that file in git: <sha>:<rs_path>, where <sha> is the module's
last-1to1 commit from the LEDGER notes, else the tag port-1to1-baseline. Those
ranges print as <ref>@a-b (ref = last-1to1:<sha> or port-1to1-baseline).

Usage:
    scripts/upstream-watch.py --to <ref> [--from 4.1.4] [--out <path.md>] [--generated-on YYYY-MM-DD]

Writes the Markdown work list and a CSV next to it (same name, .csv).
Stdlib only. All upstream git access goes through `git -C upstream`; the
rewritten-module fallback reads the superproject with `git -C <repo>`.
"""

import argparse
import csv
import datetime
import os
import re
import subprocess
import sys

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
UPSTREAM = os.path.join(REPO, "upstream")
LEDGER_PATH = os.path.join(REPO, "LEDGER.csv")

IN_SCOPE = ("libtransmission/", "daemon/", "utils/", "tests/libtransmission/", "tests/utils/")
NON_PORTED = (
    "gtk/", "qt/", "macosx/", "web/", "libtransmission-app/", "cli/", "android/", "po/",
)

APPLIES = "applies"
DEFER = "defer"
NEW = "new"
OUT = "out-of-scope"
BASE_OUT = "out-of-scope (not ported at baseline)"
BUILD = "out-of-scope (build)"
ASSETS = "assets (reused in place from upstream/; verify tests still pass)"
STATUS_ORDER = [APPLIES, DEFER, NEW, OUT, BASE_OUT, BUILD, ASSETS]

HUNK_RE = re.compile(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@")
MARKER_UP = "//@ upstream:"
LAST_1TO1_RE = re.compile(r"last-1to1:([0-9a-fA-F]{7,40})")
BASELINE_TAG = "port-1to1-baseline"
DATE_RE = re.compile(r"\d{4}-\d{2}-\d{2}")


def fail(msg):
    print(f"upstream-watch: error: {msg}", file=sys.stderr)
    sys.exit(2)


def git_run(*args):
    return subprocess.run(["git", "-C", UPSTREAM, *args], capture_output=True)


def git_out(*args):
    r = git_run(*args)
    if r.returncode != 0:
        fail(f"git {' '.join(args)}: {r.stderr.decode('utf-8', 'replace').strip()}")
    return r.stdout.decode("utf-8", "replace")


def exists_at(ref, path):
    return git_run("cat-file", "-e", f"{ref}:{path}").returncode == 0


def resolve(ref):
    r = git_run("rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}")
    if r.returncode != 0:
        fail(f"cannot resolve ref '{ref}' in upstream/")
    return r.stdout.decode().strip()


def rs_show(git_ref, rs):
    """Text of <git_ref>:<rs> from the superproject, or None if absent."""
    r = subprocess.run(["git", "-C", REPO, "show", f"{git_ref}:{rs}"], capture_output=True)
    if r.returncode != 0:
        return None
    return r.stdout.decode("utf-8", "replace")


def load_ledger():
    with open(LEDGER_PATH, newline="", encoding="utf-8") as fh:
        rows = list(csv.DictReader(fh))
    by_up = {}
    for row in rows:
        by_up.setdefault(row["upstream_path"], row)
    return by_up


def one_to_one_ref(row):
    """Return (git_ref, label) for the 1:1 text of a rewritten module."""
    m = LAST_1TO1_RE.search(row.get("notes") or "")
    if m:
        return m.group(1), f"last-1to1:{m.group(1)}"
    return BASELINE_TAG, BASELINE_TAG


def classify(path, ledger):
    if path in ledger:
        return "ledger"
    if path.startswith("tests/") and "/assets/" in path:
        return ASSETS
    base = path.rsplit("/", 1)[-1]
    if base.startswith("CMakeLists") or base.endswith((".txt", ".json", ".in")):
        return BUILD
    if (
        path.startswith(NON_PORTED)
        or path.endswith(("-win32.cc", ".mm"))
        or not path.startswith(IN_SCOPE)
    ):
        return OUT
    return NEW


def name_status(frm, to):
    """Return (git_status, old_path, new_path) entries, rename-aware, NUL-safe."""
    toks = git_out("diff", "--name-status", "-M", "-z", frm, to).split("\0")
    entries = []
    i = 0
    while i < len(toks):
        st = toks[i]
        if not st:
            i += 1
            continue
        if st[0] in "RC":
            entries.append((st, toks[i + 1], toks[i + 2]))
            i += 3
        elif st[0] == "A":
            entries.append((st, None, toks[i + 1]))
            i += 2
        elif st[0] == "D":
            entries.append((st, toks[i + 1], None))
            i += 2
        else:
            entries.append((st, toks[i + 1], toks[i + 1]))
            i += 2
    return entries


def parse_hunks(diff_text):
    """Parse -U0 hunks. Body lines are consumed by count, so '--'/'++' content is safe."""
    hunks = []
    lines = diff_text.split("\n")
    i = 0
    while i < len(lines):
        m = HUNK_RE.match(lines[i])
        if not m:
            i += 1
            continue
        a = int(m.group(1))
        b = int(m.group(2)) if m.group(2) is not None else 1
        c = int(m.group(3))
        d = int(m.group(4)) if m.group(4) is not None else 1
        i += 1
        rem, add = b, d
        body = []
        while (rem > 0 or add > 0) and i < len(lines):
            ln = lines[i]
            i += 1
            if ln.startswith("\\"):
                continue
            if ln.startswith("-") and rem > 0:
                rem -= 1
                body.append(ln)
            elif ln.startswith("+") and add > 0:
                add -= 1
                body.append(ln)
            else:
                break
        hunks.append({
            "a": a, "b": b, "c": c, "d": d,
            "first": body[0] if body else "",
            "rs_start": None, "rs_end": None, "notes": [], "ref": None,
        })
    return hunks


def parse_markers(text):
    """Return {upstream_path: section} for Rust source text.

    section = {"start": marker line, "end": last line, "markers": [line numbers of //|]}
    """
    lines = text.split("\n")
    if lines and lines[-1] == "":
        lines.pop()
    secs = {}
    cur = None
    for no, line in enumerate(lines, 1):
        # Markers may be indented (format-files.md; line-check trims start).
        s = line.lstrip(" \t")
        if s.startswith(MARKER_UP):
            if cur is not None:
                cur["end"] = no - 1
            key = s[len(MARKER_UP):].strip()
            cur = {"start": no, "end": len(lines), "markers": []}
            if key in secs:
                fail(f"duplicate '{MARKER_UP} {key}' section (line {no})")
            secs[key] = cur
        elif cur is not None and (s == "//|" or s.startswith("//| ")):
            cur["markers"].append(no)
    return secs


def parse_rs(path_abs):
    """Return parse_markers() of a Rust file on disk, or None if missing."""
    if not os.path.isfile(path_abs):
        return None
    with open(path_abs, "rb") as fh:
        return parse_markers(fh.read().decode("utf-8", "replace"))


def map_hunk(sec, h):
    """Set rs_start/rs_end on hunk h from section sec (old-side range)."""
    markers = sec["markers"]
    n = len(markers)
    a, b = h["a"], h["b"]
    if b == 0:
        # Insertion after upstream line a: before the marker of line a+1.
        pt = markers[a] if a < n else sec["end"] + 1
        h["rs_start"] = h["rs_end"] = pt
        h["notes"].append("insertion point")
        return
    if a < 1 or a > n:
        h["notes"].append(f"old line {a} outside marker range 1..{n}")
        return
    start = markers[a - 1]
    e = a + b - 1
    if e < n:
        end = markers[e] - 1
    else:
        if e > n:
            h["notes"].append(f"old range end {e} beyond marker count {n}")
        end = sec["end"]
    h["rs_start"], h["rs_end"] = start, max(start, end)


def hunk_range(start, count):
    """Upstream-side range label: a-b, a single line, or '(none, after a)'."""
    if count == 0:
        return f"(none, after {start})"
    if count == 1:
        return str(start)
    return f"{start}-{start + count - 1}"


def hunk_rust(h):
    """Rust-side range label; '<ref>@...' for hunks mapped in a rewritten module."""
    s = h["rs_start"]
    if s is None:
        return "?"
    ref = h["ref"]
    if ref is None:
        if h["b"] == 0:
            return f"ins@{s}"
        return f"{s}-{h['rs_end']}" if h["rs_end"] > s else str(s)
    if h["b"] == 0:
        return f"{ref}@ins{s}"
    e = h["rs_end"]
    return f"{ref}@{s}-{e}" if e > s else f"{ref}@{s}"


def md_cell(text, limit=80):
    text = text.replace("\t", "    ").replace("|", "\\|")
    if len(text) > limit:
        text = text[: limit - 3] + "..."
    if "`" in text:
        return text
    return f"`{text}`" if text else ""


def build_records(frm_label, frm_full, to_full, ledger):
    """One record per changed file, classified against LEDGER.csv."""
    recs = []
    for st, old, new in name_status(frm_full, to_full):
        if old is not None and old in ledger:
            up, cls = old, "ledger"
        elif new is not None and new in ledger:
            up, cls = new, "ledger"
        else:
            up = new if new is not None else old
            cls = classify(up, ledger)
            if cls == NEW and exists_at(frm_full, up):
                cls = BASE_OUT
        rec = {
            "git": st, "old": old, "new": new, "up": up, "cls": cls,
            "rs": "", "row": None, "notes": [], "hunks": [],
        }
        if cls == "ledger":
            row = ledger[up]
            rec["row"] = row
            rec["rs"] = row["rs_path"]
            rec["status"] = APPLIES if row["translated"] == "yes" else DEFER
            if row["upstream_commit"] != frm_full:
                rec["notes"].append(
                    f"ledger upstream_commit {row['upstream_commit'][:12]} != {frm_full[:12]}"
                )
            if st[0] in "RC":
                rec["notes"].append(f"git {st}: renamed to {new}")
            elif st[0] != "M":
                rec["notes"].append(f"git {st}")
        else:
            rec["status"] = cls
            if st[0] != "M":
                rec["notes"].append(f"git {st}")
            if cls == BUILD:
                rec["notes"].append("build file, not ported")
            if cls == BASE_OUT:
                rec["notes"].append("existed at baseline with no LEDGER row, not ported")
            if cls == ASSETS:
                rec["notes"].append("test asset, reused in place from upstream/; verify tests still pass")
        recs.append(rec)
    return recs


def map_hunks(recs, frm_label, frm_full, to_full):
    """Fill rec['hunks'] for ledgered files and map them to Rust lines."""
    rs_cache = {}
    for rec in recs:
        if rec["cls"] != "ledger":
            continue
        paths = [p for p in (rec["old"], rec["new"]) if p]
        diff = git_out("diff", "-U0", "-M", "--no-color", "--no-ext-diff", frm_full, to_full, "--", *paths)
        hunks = parse_hunks(diff)
        rs = rec["rs"]
        if rs not in rs_cache:
            rs_cache[rs] = parse_rs(os.path.join(REPO, rs))
        secs = rs_cache[rs]
        sec = None
        ref = None
        if secs is None:
            rec["notes"].append(f"rs_path {rs} missing")
        else:
            sec = secs.get(rec["up"])
            if sec is None:
                # Rewritten module: no markers for this file any more. Map against the 1:1 text.
                git_ref, label = one_to_one_ref(rec["row"])
                text = rs_show(git_ref, rs)
                if text is None:
                    rec["notes"].append(f"no '{MARKER_UP} {rec['up']}' section in {rs}; {label}:{rs} not found")
                else:
                    sec = parse_markers(text).get(rec["up"])
                    if sec is None:
                        rec["notes"].append(f"no '{MARKER_UP} {rec['up']}' section in {rs} or {label}:{rs}")
                    else:
                        ref = label
                        rec["notes"].append(f"rewritten module: no section in {rs}; hunks mapped against {label}:{rs}")
        if sec is not None:
            r = git_run("show", f"{frm_full}:{rec['up']}")
            if r.returncode == 0:
                data = r.stdout
                wc = data.count(b"\n") + (0 if not data or data.endswith(b"\n") else 1)
                n = len(sec["markers"])
                if n != wc:
                    rec["notes"].append(
                        f"marker-count mismatch ({n} markers vs {wc} lines in {frm_label}; mapping may be unreliable)"
                    )
        for h in hunks:
            if sec is not None:
                h["ref"] = ref
                map_hunk(sec, h)
            rec["hunks"].append(h)


def write_md(md_path, frm_label, frm_full, args_to, to_full, to_date, gen_date, recs, counts, all_hunks, unmapped):
    lines = []
    w = lines.append
    w(f"# Upstream watch: {frm_label} -> {args_to}")
    w("")
    w(f"- From: `{frm_label}` = `{frm_full}`")
    w(f"- To: `{args_to}` = `{to_full}` (commit date {to_date})")
    w(f"- Generated: {gen_date} by `scripts/upstream-watch.py`")
    w(f"- Changed files: {len(recs)}")
    w("- By status: " + ", ".join(f"{s} {counts[s]}" for s in STATUS_ORDER))
    w(f"- Hunks in ledgered files: {len(all_hunks)} (mapped {len(all_hunks) - unmapped}, unmapped {unmapped})")
    w("")
    w("Hunk mapping uses the `//@ upstream:` and `//|` markers in each Rust file; "
      "`ins@N` means insert before Rust line N; `?` means no mapping (see note).")
    w("")

    w("## Per-module work list")
    w("")
    modules = {}
    for rec in recs:
        if rec["cls"] == "ledger":
            modules.setdefault(rec["rs"], []).append(rec)
    if not modules:
        w("No ledgered files changed.")
        w("")
    for rs in sorted(modules):
        w(f"### `{rs}`")
        w("")
        for rec in sorted(modules[rs], key=lambda r: r["up"]):
            label = f"`{rec['up']}` - **{rec['status']}** (git {rec['git']})"
            if rec["new"] and rec["old"] and rec["new"] != rec["old"]:
                label += f" -> `{rec['new']}`"
            w(f"- {label}")
            for note in rec["notes"]:
                w(f"  - note: {note}")
        w("")
        rows = [(rec, h) for rec in sorted(modules[rs], key=lambda r: r["up"]) for h in rec["hunks"]]
        if rows:
            w("| upstream file | old lines | new lines | -/+ | Rust lines | first changed line |")
            w("|---|---|---|---|---|---|")
            for rec, h in rows:
                w(
                    f"| `{rec['up']}` | {hunk_range(h['a'], h['b'])} | {hunk_range(h['c'], h['d'])} | "
                    f"-{h['b']}/+{h['d']} | {hunk_rust(h)} | {md_cell(h['first'])} |"
                )
            w("")
        else:
            w("No content hunks in these upstream files (rename or mode change only).")
            w("")

    w("## Upstream commits touching in-scope files")
    w("")
    log = git_out("log", "--oneline", f"{frm_full}..{to_full}", "--", "libtransmission", "daemon", "utils", "tests/libtransmission", "tests/utils").strip()
    if log:
        w("```")
        w(log)
        w("```")
    else:
        w("None.")
    w("")

    list_section(w, recs, "New files (in-scope directory, no ledger row)", NEW)
    list_section(w, recs, "Assets (reused in place from upstream/; verify tests still pass)", ASSETS)
    list_section(w, recs, "Out-of-scope (build)", BUILD)
    list_section(w, recs, "Out-of-scope", OUT)
    list_section(w, recs, "Out-of-scope (not ported at baseline)", BASE_OUT)

    os.makedirs(os.path.dirname(md_path), exist_ok=True)
    with open(md_path, "w", encoding="utf-8") as fh:
        fh.write("\n".join(lines) + "\n")


def list_section(w, recs, title, cls_name):
    items = [rec for rec in recs if rec["cls"] == cls_name]
    w(f"## {title}")
    w("")
    if not items:
        w("None.")
        w("")
        return
    w("| path | git | note |")
    w("|---|---|---|")
    for rec in sorted(items, key=lambda r: r["up"]):
        w(f"| `{rec['up']}` | {rec['git']} | {'; '.join(rec['notes'])} |")
    w("")


def csv_rust_cols(h):
    """(rust_start, rust_end) for one hunk row. Rewritten modules: the range text in rust_start."""
    if h["rs_start"] is None:
        return "?", "?"
    if h["ref"] is not None:
        return hunk_rust(h), ""
    return h["rs_start"], h["rs_end"]


def write_csv(csv_path, recs):
    with open(csv_path, "w", newline="", encoding="utf-8") as fh:
        wr = csv.writer(fh, lineterminator="\n")
        wr.writerow([
            "status", "upstream_path", "rs_path", "old_start", "old_count",
            "new_start", "new_count", "rust_start", "rust_end", "note",
        ])
        for rec in sorted(recs, key=lambda r: (r["cls"] != "ledger", r["up"])):
            if rec["cls"] != "ledger":
                wr.writerow([rec["status"], rec["up"], "", "", "", "", "", "", "", "; ".join(rec["notes"])])
                continue
            if not rec["hunks"]:
                wr.writerow([rec["status"], rec["up"], rec["rs"], "", "", "", "", "", "",
                             "; ".join(rec["notes"] + ["no content hunks"])])
                continue
            for h in rec["hunks"]:
                notes = rec["notes"] + h["notes"]
                if h["rs_start"] is None:
                    notes = notes + ["unmapped"]
                rs_start, rs_end = csv_rust_cols(h)
                wr.writerow([
                    rec["status"], rec["up"], rec["rs"], h["a"], h["b"], h["c"], h["d"],
                    rs_start, rs_end, "; ".join(notes),
                ])


def parse_args():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--to", required=True, help="upstream ref to compare against (tag, branch, or hash)")
    ap.add_argument("--from", dest="frm", default="4.1.4", help="base ref (default: 4.1.4)")
    ap.add_argument("--out", help="output Markdown path (default: docs/upstream-watch/worklist-<to>.md)")
    ap.add_argument("--generated-on", metavar="YYYY-MM-DD",
                    help="date printed on the Generated line (default: today); lets a rerun reproduce a saved list")
    args = ap.parse_args()
    if args.generated_on is not None and not DATE_RE.fullmatch(args.generated_on):
        fail(f"--generated-on must be YYYY-MM-DD, got '{args.generated_on}'")
    return args


def output_paths(args):
    """(Markdown path, CSV path) of the work list."""
    if args.out:
        md_path = os.path.abspath(args.out)
    else:
        name = "worklist-" + args.to.replace("/", "_") + ".md"
        md_path = os.path.join(REPO, "docs", "upstream-watch", name)
    return md_path, os.path.splitext(md_path)[0] + ".csv"


def shown(p):
    rel = os.path.relpath(p, REPO)
    return p if rel.startswith("..") else rel


def summary_line(args, frm_full, to_full, recs, counts, n_hunks, unmapped, md_path, csv_path):
    return (
        f"upstream-watch {args.frm}({frm_full[:12]}) -> {args.to}({to_full[:12]}): {len(recs)} files "
        f"(applies {counts[APPLIES]}, defer {counts[DEFER]}, new {counts[NEW]}, "
        f"out-of-scope {counts[OUT]}, not-ported-at-baseline {counts[BASE_OUT]}, "
        f"build {counts[BUILD]}, assets {counts[ASSETS]}); "
        f"{n_hunks} hunks, {unmapped} unmapped; wrote {shown(md_path)} and {shown(csv_path)}"
    )


def main():
    args = parse_args()
    gen_date = args.generated_on or datetime.date.today().isoformat()

    frm_full = resolve(args.frm)
    to_full = resolve(args.to)
    to_date = git_out("log", "-1", "--format=%cs", to_full).strip()
    md_path, csv_path = output_paths(args)

    ledger = load_ledger()
    recs = build_records(args.frm, frm_full, to_full, ledger)
    map_hunks(recs, args.frm, frm_full, to_full)

    counts = {s: 0 for s in STATUS_ORDER}
    for rec in recs:
        counts[rec["status"]] += 1
    all_hunks = [h for rec in recs for h in rec["hunks"]]
    unmapped = sum(1 for h in all_hunks if h["rs_start"] is None)

    write_md(md_path, args.frm, frm_full, args.to, to_full, to_date, gen_date,
             recs, counts, all_hunks, unmapped)
    write_csv(csv_path, recs)
    print(summary_line(args, frm_full, to_full, recs, counts, len(all_hunks), unmapped, md_path, csv_path))
    return 0


if __name__ == "__main__":
    sys.exit(main())

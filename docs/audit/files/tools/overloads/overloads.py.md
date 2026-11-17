# tools/overloads/overloads.py
lines: 467 | unsafe: 0

## BUG?
- tools/overloads/overloads.py:1 — shebang `#!/usr/bin/env python3 -I` passes "python3 -I" as one program name on Linux and macOS, so direct execution fails; the usage line 2 (`python3 -I ...`) is the only working invocation.
- tools/overloads/overloads.py:47-49 — `eval_cond` returns False on any exception, so an unparseable `#if` (e.g. one containing `?:` or `<<`) silently drops its branch with no warning, and the overload set changes without notice.
- tools/overloads/overloads.py:452 — `os.path.exists` silently drops listed module files that are missing, so an incomplete module yields wrong or missing overload sets without any message.
- tools/overloads/overloads.py:446-448 — modules are keyed by the basename stem of `rs_path` only, so two modules with the same stem in different crates would be merged into one scope and produce false overload sets.
- tools/overloads/overloads.py:182-183 — `split_params` counts `<` at depth 0 as an angle bracket, so an unparenthesised `<` in a default argument (e.g. `bool b = x < 3, int y`) suppresses the comma split and swallows the following parameter.
- tools/overloads/overloads.py:72-74 — the char-literal regex can match `'0'` inside a digit-separated number such as `1'0'0`, replacing part of a number with `0`.

## UNSAFE
- none

## RUSTIFY
- none

## DRY / YAGNI / KISS
- tools/overloads/overloads.py:322 and 324 — `if prev == ">" or prev == "~": pass` and `depth += 1 if False else 0` are no-ops; `depth` never changes, so the depth bookkeeping in lines 313-324 is dead.
- tools/overloads/overloads.py:355 — `before = toks[:k] if qual or True else []` is overwritten on line 356 and never used.
- tools/overloads/overloads.py:400 and 405 — `dd.sig` is assigned twice; the first value (line 400) is dead.
- tools/overloads/overloads.py:409 and 410 — `build_module` takes `root` and sets `ctx` that are never used.
- tools/overloads/overloads.py:212 — `parse_file(path, ctx)` never reads `ctx`; the parameter is dead.
- tools/overloads/overloads.py:213 — `open(...).read()` leaves the file handle unclosed; a `with` block would be the usual form.
- tools/overloads/overloads.py:17-21 and 22 — the DEFINED and VALUES tables duplicate the `__cplusplus` and `__GNUC__` entries (DEFINED line 16 and VALUES line 22); one source of truth would avoid drift.

## COMPLEXITY
- tools/overloads/overloads.py:handle (line 288-406) — roughly 35 branch points, nesting 4, ~120 lines; the name/qualifier/operator/ctor logic is interleaved.
- tools/overloads/overloads.py:parse_file (line 212-285) — roughly 25 branch points, nesting 4 (brace-kind classification inside the token loop).
- tools/overloads/overloads.py:preprocess (line 52-112) — roughly 20 branch points (comment/string scanning plus `#if` stack).
- tools/overloads/overloads.py:norm_type (line 123-145) and split_params (line 177-189) — each under 10 branches.

## REWRITE?
yes — the C++ declaration parser is a token-level heuristic with silent failure paths (lines 47-49, 452); a real parser (libclang or tree-sitter) would remove the hand-rolled template, operator and qualifier handling that makes `handle` hard to verify.

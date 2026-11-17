# tools/rpcdiff/capture_remote.py
lines: 135 | unsafe: 0

## BUG?
- tools/rpcdiff/capture_remote.py:111 — `subprocess.run(..., timeout=60)` raises `TimeoutExpired` with no handler, so one hung invocation aborts `main` before the output file is written (line 124) and before the daemon is stopped (lines 127-131).
- tools/rpcdiff/capture_remote.py:97 — `shutil.copytree("/content", "/dl")` raises FileExistsError if `/dl` already exists, so the script cannot be rerun in the same container.
- tools/rpcdiff/capture_remote.py:101-106 — after 60 failed readiness probes the loop ends silently and the capture continues against a daemon that never started, so every invocation fails with no clear error.
- tools/rpcdiff/capture_remote.py:19 — `sys.argv[1]` is read at import with no check, so running without an argument gives an IndexError rather than the usage line the docstring promises.
- tools/rpcdiff/capture_remote.py:75-79 — each proxied request opens an `HTTPConnection` that is never closed, leaking one socket per request for the life of the capture.
- tools/rpcdiff/capture_remote.py:81 — `body.decode("utf-8")` raises on a non-UTF-8 body inside the request handler, which drops the client connection (the response at lines 82-88 is never sent).
- tools/rpcdiff/capture_remote.py:90 — `do_GET = do_POST` sends GET requests through the same logging path, so an empty body is appended to the log and later written as a `raw: ""` step (line 122).

## UNSAFE
- none

## RUSTIFY
- tools/rpcdiff/capture_remote.py:69 — `log = []` is a class-level mutable list shared across handler instances, used as global state; it should be passed in or owned by the server object.
- tools/rpcdiff/capture_remote.py:19-21 — module-level globals (`OUT`, `T`, `MAGNET`) are read from `sys.argv` at import time; passing them as parameters would avoid import-time side effects.
- tools/rpcdiff/capture_remote.py:135 — `main()` is called unconditionally at import instead of under `if __name__ == "__main__":`.
- tools/rpcdiff/capture_remote.py:75-79 — the connection is opened and closed by hand with no `try`/`with`, so an exception in `getresponse` also leaks it.

## DRY / YAGNI / KISS
- tools/rpcdiff/capture_remote.py:50 — `["-t", "1", "-s"]` appears twice in the same line (the second occurrence is at the end of line 50); the repeat is either accidental or needs a comment saying why it is meant to be captured twice.
- tools/rpcdiff/capture_remote.py:37,46 — `["-t", "1", "-it"]` appears twice (lines 37 and 46), and line 48 repeats `["-t", "1", "-g", "all"]`; the duplicates add a second identical capture unless the state change between them is intended.
- tools/rpcdiff/capture_remote.py:25,41,61,63 — `["-l"]`, `["-lg"]` and `["-si"]` / `["-st"]` recur in several places; this is intentional state sampling only if each repeat is meant to see a changed state, which the comment at line 23 does not say.
- tools/rpcdiff/capture_remote.py:33 — the `# duplicate` entry deliberately repeats `multi.torrent`; the duplicate-add case is the intent here, so this one is not a defect.

## COMPLEXITY
- tools/rpcdiff/capture_remote.py:main (lines 96-132) — about 9 branch points across the readiness loop, the per-command loop and the `--exit` check, nesting depth 3.
- tools/rpcdiff/capture_remote.py:Proxy.do_POST (lines 72-88) — about 4 branch points, including the 409 filter at line 80.

## REWRITE?
no — it is a short capture script; the fixes are local (timeout handling, readiness failure, closing connections) and do not justify a rewrite.

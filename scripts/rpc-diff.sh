#!/usr/bin/env bash
# Phase 4 U3: RPC differential. The same request sequence goes to the C++ reference daemon
# (rusty-transmission/reference:4.1.4) and to the Rust daemon (target/linux/debug, run from the dev image);
# the JSON responses are normalised and diffed structurally. Everything runs in Docker on a network
# created with --internal (no route to the outside); DHT, LPD, PEX and port forwarding are disabled.
#
# Usage: scripts/rpc-diff.sh                 all groups, then the report
#        scripts/rpc-diff.sh run G [G ...]   only the named groups (results are merged into target/rpc-diff/results)
#        scripts/rpc-diff.sh report          rebuild ci-logs/rpc-diff-p4.log from the stored results
#        scripts/rpc-diff.sh groups          list the corpus groups
# Env:   SELF=1     noise floor: the second daemon is another reference daemon (log suffix -self)
#        PROFILE=release|debug  Rust build to test (default release: the reference is built -DNDEBUG, so the
#                  Rust debug build adds debug-only TR_ASSERT aborts, D-163(c)); log suffix -debug for debug
#        RPCDIFF_NO_SCOPED=1  do not normalise the tracker_stats bookkeeping fields (evidence run, see the doc)
#        BUILD=1   build the Rust daemon first (scripts/dev.sh cargo build -p daemon -p utils); the build lock
#                  convention of D-104 is the caller's business
#        REFRESH=1 regenerate the fixtures (content + .torrent files)
# Files: tools/rpcdiff/{rpcdiff.py,report.py,gen_corpus.py,gen_fixtures.py,settings.json,requests/}
#        target/rpc-diff/{data,results-PROFILE}  ci-logs/rpc-diff-p4[-debug].log  ci-logs/rpc-diff-p4[-debug]-results.json
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
REF_IMG=rusty-transmission/reference:4.1.4
DEV_IMG=rusty-transmission/dev:latest
W="$root/target/rpc-diff"
T="$root/tools/rpcdiff"
PROFILE="${PROFILE:-release}"
[ -n "${SELF:-}" ] && PROFILE=self
RES="$W/results-$PROFILE"
SUF=""; [ "$PROFILE" = release ] || SUF="-$PROFILE"
BIN="$root/target/linux/$PROFILE"
[ "$PROFILE" = self ] && BIN="$root/target/linux/release"
# regex of step ids to skip. PROFILE=debug defaults to the requests that trip a debug-only TR_ASSERT in the Rust
# build (compiled out under the reference's -DNDEBUG, D-163(c)); each one aborts the daemon, see docs/phase4/U3-rpc.md
DEBUG_SKIP='anti_brute_force_threshold-invalid|queue_stalled_minutes-invalid|seed_idle_mode-invalid|seed_ratio_mode-invalid|malformed\.[0-9]+\.duplicate-keys'
if [ -z "${SKIP+x}" ]; then SKIP=""; [ "$PROFILE" = debug ] && SKIP="$DEBUG_SKIP"; fi
cmd="${1:-all}"; shift || true
hfail=0   # set when a group harness run fails; makes the script exit non-zero
mkdir -p "$W" "$RES" "$root/ci-logs"

groups_list() {
  python3 -I -c 'import json,sys
for e in json.load(open(sys.argv[1])):
    print(e["group"])' "$T/requests/manifest.json"
}

net="rpcdiff-net-$$"
rd="rdref-$$"; ru="rdrust-$$"
cleanup() {
  docker rm -f "$rd" "$ru" >/dev/null 2>&1
  docker network rm "$net" >/dev/null 2>&1
}

make_meta() {
  python3 -I - "$RES/meta.json" "$PROFILE" "$BIN" <<'EOF'
import json, subprocess, sys, datetime
def sh(*a):
    return subprocess.run(a, capture_output=True, text=True).stdout.strip()
m = {
 "date": datetime.datetime.now(datetime.timezone.utc).isoformat(),
 "git_head": sh("git", "rev-parse", "--short", "HEAD"),
 "reference_image": sh("docker", "image", "inspect", "-f", "{{.Id}}", "rusty-transmission/reference:4.1.4")[:19],
 "dev_image": sh("docker", "image", "inspect", "-f", "{{.Id}}", "rusty-transmission/dev:latest")[:19],
 "rust_profile": sys.argv[2],
 "rust_daemon": sh("ls", "-l", sys.argv[3] + "/transmission-daemon"),
}
json.dump(m, open(sys.argv[1], "w"), indent=1)
EOF
}

run_report() {
  make_meta
  docker run --rm -v "$T":/t:ro -v "$RES":/results -v "$root/ci-logs":/ci-logs "$REF_IMG" \
    python3 -I /t/report.py --results /results --manifest /t/requests/manifest.json \
      --out "/ci-logs/rpc-diff-p4$SUF.log" --json "/ci-logs/rpc-diff-p4$SUF-results.json"
}

case "$cmd" in
groups) groups_list; exit 0 ;;
capture-remote)
  # regenerate tools/rpcdiff/requests/remote.jsonl from the reference transmission-remote (no network at all)
  [ -d "$W/data/torrents" ] || { echo "run a group first (fixtures)"; exit 1; }
  rm -rf "$W/cap"; mkdir -p "$W/cap/cfg"; cp "$T/settings.json" "$W/cap/cfg/settings.json"
  docker run --rm --network none -v "$T":/t:ro -v "$W/data":/data:ro -v "$W/data/content":/content:ro \
    -v "$W/cap/cfg":/cfg -v "$W/cap":/out "$REF_IMG" timeout 300 python3 -I /t/capture_remote.py /out/remote.jsonl || exit 1
  cp "$W/cap/remote.jsonl" "$T/requests/remote.jsonl"
  python3 -I "$T/gen_corpus.py" | tail -2
  exit 0 ;;
report) run_report; exit $? ;;
all) set -- $(groups_list) ;;
run) ;;
*) echo "usage: $0 [all|run G..|report|groups]"; exit 2 ;;
esac

if [ "${BUILD:-}" = 1 ]; then
  "$root/scripts/dev.sh" cargo build $([ "$PROFILE" = release ] && echo --release) -p daemon -p utils 2>&1 | tail -3
fi
[ -x "$BIN/transmission-daemon" ] || { echo "FAIL: $BIN/transmission-daemon missing (BUILD=1)"; exit 1; }

# ---- fixtures ------------------------------------------------------------------------------
python3 -I "$T/gen_corpus.py" >/dev/null || exit 1
if [ ! -f "$W/data/torrents/rust-created.torrent" ] || [ -n "${REFRESH:-}" ]; then
  rm -rf "$W/data"; mkdir -p "$W/data"
  docker run --rm -v "$T":/t:ro -v "$W/data":/o "$REF_IMG" \
    python3 -I /t/gen_fixtures.py /o /usr/local/bin/transmission-create || exit 1
  docker run --rm -v "$T":/t:ro -v "$W/data":/o -v "$BIN":/rt:ro "$DEV_IMG" \
    python3 -I /t/gen_fixtures.py /o /rt/transmission-create rust || exit 1
fi

# ---- isolated network ----------------------------------------------------------------------
trap cleanup EXIT
docker network create --internal "$net" >/dev/null || exit 1
[ "$(docker network inspect -f '{{.Internal}}' "$net")" = true ] || { echo "FAIL: network is not internal"; exit 1; }

glist=("$@")
for g in "${glist[@]}"; do
  entry=$(python3 -I - "$T/requests/manifest.json" "$g" <<'EOF'
import json, sys
for e in json.load(open(sys.argv[1])):
    if e["group"] == sys.argv[2]:
        print(e["file"], e["style"], int(e["closes"])); break
EOF
)
  [ -n "$entry" ] || { echo "unknown group $g"; continue; }
  set -- $entry; file=$1; style=$2; closes=$3
  echo "=== group $g ($file, $style)"
  rm -rf "$W/cfg"; mkdir -p "$W/cfg"
  python3 -I - "$T/settings.json" "$T/requests/manifest.json" "$g" "$W/cfg/settings.json" <<'EOF'
import json, sys
s = json.load(open(sys.argv[1]))
for e in json.load(open(sys.argv[2])):
    if e["group"] == sys.argv[3]:
        s.update(e["settings"])
json.dump(s, open(sys.argv[4], "w"), indent=4)
EOF
  docker rm -f "$rd" "$ru" >/dev/null 2>&1
  docker create --name "$rd" --network "$net" -e TRANSMISSION_WEB_HOME=/web "$REF_IMG" \
    transmission-daemon -f -g /cfg >/dev/null || exit 1
  if [ -n "${SELF:-}" ]; then # noise floor: a second reference daemon instead of the Rust one
    docker create --name "$ru" --network "$net" -e TRANSMISSION_WEB_HOME=/web "$REF_IMG" \
      transmission-daemon -f -g /cfg >/dev/null || exit 1
  else
  docker create --name "$ru" --network "$net" -e RUST_BACKTRACE=1 -e TRANSMISSION_WEB_HOME=/web -v "$BIN":/rt:ro "$DEV_IMG" \
    /rt/transmission-daemon -f -g /cfg >/dev/null || exit 1
  fi
  for c in "$rd" "$ru"; do
    docker cp "$W/cfg" "$c":/cfg
    docker cp "$W/data/content" "$c":/dl
    docker cp "$W/data" "$c":/data
    docker cp "$root/upstream/web/public_html" "$c":/web
  done
  docker start "$rd" "$ru" >/dev/null || exit 1
  docker run --rm --network "$net" -e RPCDIFF_NO_SCOPED="${RPCDIFF_NO_SCOPED:-}" -v "$T":/t:ro -v "$W/data":/data:ro -v "$RES":/results "$REF_IMG" \
    timeout 560 python3 -I /t/rpcdiff.py run --group "$g" --file "$(basename "$file")" --corpus /t/requests --data /data \
      --ref "$rd" --rust "$ru" --style "$style" --skip "$SKIP" --out "/results/$g.json"
  hrc=$?
  for pair in "$rd:ref" "$ru:rust"; do
    c=${pair%:*}; side=${pair#*:}
    if [ "$closes" = 1 ]; then # when did the process really exit after session_close (State.FinishedAt)? wait is bounded
      perl -e 'alarm 45; exec "docker", "wait", $ARGV[0]' "$c" >/dev/null 2>&1
      docker inspect -f '{{.State.FinishedAt}}' "$c" >"$RES/$g.$side.finished"
    fi
    docker inspect -f '{{.State.Status}} {{.State.ExitCode}} oom={{.State.OOMKilled}}' "$c" >"$RES/$g.$side.exit"
    if [ "$(docker inspect -f '{{.State.Running}}' "$c")" = true ]; then
      docker stop -t 10 "$c" >/dev/null 2>&1
      docker inspect -f 'stopped-by-harness:{{.State.ExitCode}}' "$c" >>"$RES/$g.$side.exit"
    fi
    docker logs "$c" 2>&1 | tail -n 150 >"$RES/$g.$side.log"
    rm -rf "$RES/$g.$side.cfg"; docker cp "$c":/cfg "$RES/$g.$side.cfg" >/dev/null 2>&1
  done
  docker rm -f "$rd" "$ru" >/dev/null 2>&1
  [ $hrc -eq 0 ] || { echo "harness exit $hrc for group $g"; hfail=1; }
done
report_rc=0
[ "$cmd" = all ] && { run_report; report_rc=$?; }
exit $((hfail || report_rc))

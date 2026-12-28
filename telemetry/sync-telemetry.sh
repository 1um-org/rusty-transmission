#!/usr/bin/env bash
#
# Mac telemetry sync script for rusty-transmission (#3, #30-ops).
#
# Preserves zero-argument LaunchAgent invocation, plus:
#   --backfill
#   --since YYYY-MM-DD
#   --selftest <tmpdir>
#
# Exit status: 0 success/help, 1 sync or self-test failure, 2 usage error.
#
# Transport:
#   Verified SSH + rsync (StrictHostKeyChecking=yes, BatchMode=yes, optional
#   UserKnownHostsFile via TOWER_KNOWN_HOSTS). Never uses plaintext HTTP or
#   .telemetry.netrc. Never logs hostnames, usernames, IPs, or credentials.

set -euo pipefail
umask 077

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
BACKFILL=0
SINCE_DATE=""
SELFTEST_DIR=""
ACTIVE_STAGE_ROOT=""
SSH_CONTROL_PATH=""
SSH_MASTER_STARTED=0

stop_ssh_master() {
  if (( SSH_MASTER_STARTED == 1 )) && [[ -n "${SSH_CONTROL_PATH:-}" ]]; then
    (cd "$ACTIVE_STAGE_ROOT" && "$SYNC_SSH_BIN" "${SSH_OPTS[@]}" \
      -o "ControlPath=$SSH_CONTROL_PATH" -O exit "$TOWER_SSH_TARGET") >/dev/null 2>&1 || true
    SSH_MASTER_STARTED=0
  fi
}

cleanup_active_stage_root() {
  stop_ssh_master
  if [[ -n "${ACTIVE_STAGE_ROOT:-}" && -d "$ACTIVE_STAGE_ROOT" ]]; then
    rm -rf "$ACTIVE_STAGE_ROOT"
    ACTIVE_STAGE_ROOT=""
  fi
}

usage() {
  cat <<'EOF'
Usage: sync-telemetry.sh [--backfill] [--since YYYY-MM-DD] [--selftest <tmpdir>]
EOF
}

while (( $# > 0 )); do
  case "$1" in
    --backfill)
      BACKFILL=1
      shift
      ;;
    --since)
      if (( $# < 2 )); then
        echo "ERROR: --since requires YYYY-MM-DD" >&2
        exit 2
      fi
      SINCE_DATE="$2"
      if [[ ! "$SINCE_DATE" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]]; then
        echo "ERROR: invalid --since date format (expected YYYY-MM-DD)" >&2
        exit 2
      fi
      shift 2
      ;;
    --selftest)
      if (( $# < 2 )); then
        echo "ERROR: --selftest requires a directory argument" >&2
        exit 2
      fi
      SELFTEST_DIR="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "ERROR: unknown argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

init_config() {
  SYNC_DATA_DIR="${SYNC_DATA_DIR:-$SCRIPT_DIR}"
  TOWER_SSH_TARGET="${TOWER_SSH_TARGET:-root@tower.local}"
  TOWER_KNOWN_HOSTS="${TOWER_KNOWN_HOSTS:-}"
  TOWER_RT_DIR="${TOWER_RT_DIR:-/mnt/user/appdata/rusty-rt-telemetry}"
  TOWER_VPN_DIR="${TOWER_VPN_DIR:-/mnt/user/appdata/rusty-vpn-telemetry}"
  TOWER_WEB_DIR="${TOWER_WEB_DIR:-/mnt/user/appdata/rusty-web-telemetry}"
  SYNC_RSYNC_BIN="${SYNC_RSYNC_BIN:-rsync}"
  SYNC_SSH_BIN="${SYNC_SSH_BIN:-ssh}"
  SYNC_GAP_LOOKBACK_DAYS="${SYNC_GAP_LOOKBACK_DAYS:-7}"
  SYNC_TODAY_OVERRIDE="${SYNC_TODAY_OVERRIDE:-}"
  if [[ "$SYNC_SSH_BIN" == */* ]]; then
    SYNC_SSH_BIN="$(cd "$(dirname "$SYNC_SSH_BIN")" && pwd)/$(basename "$SYNC_SSH_BIN")"
  fi
  if [[ "$SYNC_RSYNC_BIN" == */* ]]; then
    SYNC_RSYNC_BIN="$(cd "$(dirname "$SYNC_RSYNC_BIN")" && pwd)/$(basename "$SYNC_RSYNC_BIN")"
  fi
  if [[ -n "$TOWER_KNOWN_HOSTS" && "$TOWER_KNOWN_HOSTS" != /* ]]; then
    TOWER_KNOWN_HOSTS="$(cd "$(dirname "$TOWER_KNOWN_HOSTS")" && pwd)/$(basename "$TOWER_KNOWN_HOSTS")"
  fi
}

iso_now() {
  date -u +%Y-%m-%dT%H:%M:%SZ
}

today_date() {
  if [[ -n "$SYNC_TODAY_OVERRIDE" ]]; then
    printf '%s\n' "$SYNC_TODAY_OVERRIDE"
  else
    date -u +%Y-%m-%d
  fi
}

append_sync_log() {
  local line="$1"
  local log_file="$SYNC_DATA_DIR/telemetry-sync.log"
  mkdir -p "$SYNC_DATA_DIR"
  if [[ ! -e "$log_file" ]]; then
    (umask 077 && : > "$log_file")
  fi
  chmod 0600 "$log_file"
  printf '%s %s\n' "$(iso_now)" "$line" >> "$log_file"
}

build_ssh_opts() {
  SSH_OPTS=(-o StrictHostKeyChecking=yes -o BatchMode=yes
    -o ConnectTimeout=10 -o ConnectionAttempts=1
    -o ServerAliveInterval=5 -o ServerAliveCountMax=2)
  if [[ -n "$TOWER_KNOWN_HOSTS" ]]; then
    SSH_OPTS+=(-o "UserKnownHostsFile=$TOWER_KNOWN_HOSTS")
  fi
}

# Validate all staged JSON files and atomically move valid ones to dest_root.
# Invalid files are quarantined in .telemetry-rejected/ and existing valid
# destination files are preserved.
validate_and_install_tree() {
  local stage_dir="$1"
  local dest_dir="$2"
  local kind="$3"   # rt | vpn | web
  local since_date="$4"
  local rejected_dir="$SYNC_DATA_DIR/.telemetry-rejected"

  mkdir -p "$dest_dir" "$rejected_dir"
  chmod 0700 "$rejected_dir"

  /usr/bin/python3 - "$stage_dir" "$dest_dir" "$rejected_dir" "$kind" "$since_date" "$(iso_now)" <<'PY'
import datetime
import hashlib
import json
import os
import re
import shutil
import stat
import sys
import tempfile

stage_dir, dest_dir, rejected_dir, kind, since_date, ts_iso = sys.argv[1:7]

MAX_BYTES = 10 * 1024 * 1024
IPV4_RE = re.compile(r"\b(?:[0-9]{1,3}\.){3}[0-9]{1,3}\b")
URL_RE = re.compile(r"(?:https?|ftp|socks5?)://", re.IGNORECASE)
CRED_RE = re.compile(r"(?:password|secret|token|netrc|authorization|://[^/\s]+:[^/\s]+@)", re.IGNORECASE)
BUILD_COMMIT_RE = re.compile(r"^[A-Za-z0-9._-]{1,64}$")
RT_REQUIRED_SECTIONS = (
    "meta",
    "process",
    "reactor_disk",
    "transport",
    "swarm",
    "discovery",
    "network_privacy",
    "rpc",
)
DATE_IN_NAME_RE = re.compile(r"(20\d{2}-\d{2}-\d{2})")


def has_leak(obj):
    if isinstance(obj, str):
        if IPV4_RE.search(obj) or URL_RE.search(obj) or CRED_RE.search(obj):
            return True
        return False
    if isinstance(obj, list):
        return any(has_leak(x) for x in obj)
    if isinstance(obj, dict):
        return any(has_leak(k) or has_leak(v) for k, v in obj.items())
    return False


def validate_rt_payload(rt_obj):
    if not isinstance(rt_obj, dict):
        return "rt_not_object"
    for sec in RT_REQUIRED_SECTIONS:
        if not isinstance(rt_obj.get(sec), dict):
            return f"missing_section:{sec}"
    meta = rt_obj["meta"]
    boot = meta.get("boot_unix_s")
    cap = meta.get("captured_unix_s")
    commit = meta.get("build_commit")
    if not isinstance(boot, int) or isinstance(boot, bool) or boot <= 0:
        return "invalid_boot_unix_s"
    if not isinstance(cap, int) or isinstance(cap, bool) or cap <= 0:
        return "invalid_captured_unix_s"
    if not isinstance(commit, str) or not BUILD_COMMIT_RE.match(commit):
        return "invalid_build_commit"
    return None


def validate_file(rel_path, raw_bytes):
    if len(raw_bytes) == 0:
        return "empty_file"
    if len(raw_bytes) > MAX_BYTES:
        return "payload_too_large"
    try:
        data = json.loads(raw_bytes.decode("utf-8"))
    except Exception:
        return "invalid_json"

    if not isinstance(data, (dict, list)):
        return "json_root_not_container"

    if has_leak(data):
        return "sensitive_string_leak"

    if kind == "rt":
        norm_rel = rel_path.replace(os.sep, "/")
        if norm_rel.startswith("daily-utc/") or norm_rel.startswith("snapshots/"):
            if not isinstance(data, dict):
                return "envelope_not_object"
            if data.get("schema_version") != 1:
                return "invalid_envelope_schema_version"
            for num_k in ("captured_unix_s", "boot_unix_s"):
                v = data.get(num_k)
                if not isinstance(v, int) or isinstance(v, bool) or v <= 0:
                    return f"invalid_envelope_{num_k}"
            commit = data.get("build_commit")
            if not isinstance(commit, str) or not BUILD_COMMIT_RE.match(commit):
                return "invalid_envelope_build_commit"
            err = validate_rt_payload(data.get("rt"))
            if err:
                return err
        elif norm_rel.startswith("daily-rt-raw/"):
            err = validate_rt_payload(data)
            if err:
                return err

    return None


def record_rejection(rel_path, raw_bytes, reason):
    diag = {
        "timestamp": ts_iso,
        "source": kind,
        "rel_path": rel_path,
        "reason": reason,
        "payload_bytes": len(raw_bytes),
        "payload_sha256": hashlib.sha256(raw_bytes).hexdigest(),
    }
    fd, diag_path = tempfile.mkstemp(prefix="rejected-", suffix=".json", dir=rejected_dir)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            json.dump(diag, f, separators=(",", ":"), sort_keys=True)
            f.write("\n")
        os.chmod(diag_path, 0o600)
    except Exception:
        try:
            os.unlink(diag_path)
        except OSError:
            pass


accepted = 0
rejected = 0

for root, _, files in os.walk(stage_dir):
    for name in sorted(files):
        if not name.endswith(".json"):
            continue
        src_path = os.path.join(root, name)
        rel_path = os.path.relpath(src_path, stage_dir)

        if since_date:
            m = DATE_IN_NAME_RE.search(rel_path)
            if m and m.group(1) < since_date:
                continue

        with open(src_path, "rb") as f:
            raw_bytes = f.read()

        target_path = os.path.join(dest_dir, rel_path)
        try:
            existing_stat = os.lstat(target_path)
            if stat.S_ISREG(existing_stat.st_mode) and existing_stat.st_size == len(raw_bytes):
                fd = os.open(target_path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
                with os.fdopen(fd, "rb") as existing:
                    if stat.S_ISREG(os.fstat(existing.fileno()).st_mode) \
                            and existing.read() == raw_bytes:
                        # Historical snapshots already installed byte-for-byte do
                        # not need to pass current validation rules again.
                        os.fchmod(existing.fileno(), 0o600)
                        accepted += 1
                        continue
        except (FileNotFoundError, OSError):
            pass

        err = validate_file(rel_path, raw_bytes)
        if err:
            record_rejection(rel_path, raw_bytes, err)
            rejected += 1
            continue

        target_parent = os.path.dirname(target_path)
        os.makedirs(target_parent, mode=0o700, exist_ok=True)

        fd, tmp_path = tempfile.mkstemp(prefix=".sync.", dir=target_parent)
        try:
            with os.fdopen(fd, "wb") as tf:
                tf.write(raw_bytes)
            os.chmod(tmp_path, 0o600)
            os.replace(tmp_path, target_path)
            accepted += 1
        except Exception:
            try:
                os.unlink(tmp_path)
            except OSError:
                pass
            raise

print(f"accepted={accepted} rejected={rejected}")
PY
}

# Deduplicated missing-day alerting (#30-ops).
# Maintains $SYNC_DATA_DIR/.missing-days-alerted.json (0600).
# Only emits a single WARN missing_prior_days=... line to telemetry-sync.log
# when NEW missing dates are discovered; never re-warns for previously alerted dates.
check_missing_days_dedup() {
  local rt_daily_dir="$SYNC_DATA_DIR/synced/rt/daily-utc"
  local state_file="$SYNC_DATA_DIR/.missing-days-alerted.json"
  local today_str
  today_str="$(today_date)"

  local new_missing_summary=""
  new_missing_summary="$(/usr/bin/python3 - "$rt_daily_dir" "$state_file" "$today_str" "$SYNC_GAP_LOOKBACK_DAYS" "$(iso_now)" <<'PY'
import datetime
import json
import os
import re
import sys
import tempfile

rt_daily_dir, state_file, today_str, lookback_str, ts_iso = sys.argv[1:6]
today = datetime.date.fromisoformat(today_str)
try:
    lookback = int(lookback_str)
except ValueError:
    lookback = 7
if not 1 <= lookback <= 36500:
    lookback = 7

pat = re.compile(r"^(\d{4}-\d{2}-\d{2})\.json$")
dates = set()
if os.path.isdir(rt_daily_dir):
    for name in os.listdir(rt_daily_dir):
        m = pat.match(name)
        if not m:
            continue
        try:
            d = datetime.date.fromisoformat(m.group(1))
        except ValueError:
            continue
        if d < today:
            dates.add(d)

if not dates:
    sys.exit(0)

earliest = min(dates)
yesterday = today - datetime.timedelta(days=1)
if earliest > yesterday:
    sys.exit(0)

missing = []
cur = max(earliest, today - datetime.timedelta(days=lookback))
while cur <= yesterday:
    if cur not in dates:
        missing.append(cur.isoformat())
    cur += datetime.timedelta(days=1)

alerted = {}
if os.path.isfile(state_file):
    try:
        with open(state_file, "r", encoding="utf-8") as f:
            loaded = json.load(f)
            if isinstance(loaded, dict) and isinstance(loaded.get("alerted_dates"), dict):
                alerted = loaded["alerted_dates"]
    except Exception:
        alerted = {}

new_missing = [d for d in missing if d not in alerted]
if new_missing:
    for d in new_missing:
        alerted[d] = ts_iso
    state_dir = os.path.dirname(state_file)
    os.makedirs(state_dir, mode=0o700, exist_ok=True)
    fd, tmp_path = tempfile.mkstemp(prefix=".missing-days.", dir=state_dir)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as f:
            json.dump({"schema_version": 1, "alerted_dates": alerted}, f, separators=(",", ":"), sort_keys=True)
            f.write("\n")
        os.chmod(tmp_path, 0o600)
        os.replace(tmp_path, state_file)
    except Exception:
        try:
            os.unlink(tmp_path)
        except OSError:
            pass
        raise

    if len(new_missing) <= 10:
        summary = ",".join(new_missing)
    else:
        summary = f"{len(new_missing)}_days({new_missing[0]}..{new_missing[-1]})"
    print(f"WARN missing_prior_days={summary} count={len(new_missing)}")
PY
)"

  if [[ -n "$new_missing_summary" ]]; then
    append_sync_log "$new_missing_summary"
  fi
}

rsync_tree() {
  local remote_subdir="$1"
  local local_stage="$2"
  shift 2
  mkdir -p "$local_stage"
  local_stage="$(cd "$local_stage" && pwd)"
  local ssh_cmd=""
  local arg quoted
  for arg in "$SYNC_SSH_BIN" "${SSH_OPTS[@]}" -o ControlMaster=auto \
    -o ControlPersist=60 -o "ControlPath=$SSH_CONTROL_PATH"; do
    arg="${arg//\"/\"\"}"
    quoted="\"$arg\""
    ssh_cmd+=" $quoted"
  done
  (cd "$ACTIVE_STAGE_ROOT" && "$SYNC_RSYNC_BIN" -a --timeout=30 "$@" \
    -e "$ssh_cmd" "$TOWER_SSH_TARGET:$remote_subdir/" \
    "$local_stage/") >/dev/null 2>&1
}

run_sync() {
  init_config
  build_ssh_opts

  mkdir -p "$SYNC_DATA_DIR/synced/rt" "$SYNC_DATA_DIR/synced/vpn" "$SYNC_DATA_DIR/synced/web"
  chmod 0700 "$SYNC_DATA_DIR/synced"

  local stage_root
  stage_root="$(mktemp -d "$SYNC_DATA_DIR/.sync-stage.XXXXXX")"
  chmod 0700 "$stage_root"
  ACTIVE_STAGE_ROOT="$stage_root"
  trap cleanup_active_stage_root EXIT

  # A single bounded authenticated preflight precedes every source transfer.
  # Keep its socket private and short-lived; never expose SSH's diagnostic text.
  SSH_CONTROL_PATH="c"
  local preflight_rc=0
  (cd "$stage_root" && /usr/bin/python3 - "$SYNC_SSH_BIN" "${SSH_OPTS[@]}" \
    -o "ControlMaster=yes" -o "ControlPersist=60" \
    -o "ControlPath=$SSH_CONTROL_PATH" -MNf "$TOWER_SSH_TARGET" <<'PY') || preflight_rc=$?
import subprocess
import sys

try:
    result = subprocess.run(sys.argv[1:], stdin=subprocess.DEVNULL,
                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                            timeout=15, check=False)
except subprocess.TimeoutExpired:
    sys.exit(124)
except OSError:
    sys.exit(127)
sys.exit(result.returncode)
PY
  if (( preflight_rc != 0 )); then
    if (( preflight_rc == 124 )); then
      append_sync_log "ERROR ssh_preflight_failed class=timeout"
    else
      append_sync_log "ERROR ssh_preflight_failed class=connection"
    fi
    return 1
  fi
  SSH_MASTER_STARTED=1

  local rt_stage="$stage_root/rt"
  local vpn_stage="$stage_root/vpn"
  local web_stage="$stage_root/web"
  mkdir -p "$rt_stage/snapshots" "$rt_stage/daily-utc" "$rt_stage/daily-rt-raw" "$vpn_stage" "$web_stage"

  local had_error=0
  local since_arg="$SINCE_DATE"
  if (( BACKFILL == 1 )); then
    since_arg=""
  fi

  # 1. Sync RT (snapshots/, daily-utc/, daily-rt-raw/)
  local sub
  local rt_subdirs=(snapshots daily-utc daily-rt-raw)
  local rt_failed=0
  for sub in "${rt_subdirs[@]}"; do
    if ! rsync_tree "$TOWER_RT_DIR/$sub" "$rt_stage/$sub"; then
      append_sync_log "ERROR sync_failed source=rt subdir=$sub"
      had_error=1
      rt_failed=$((rt_failed + 1))
    fi
  done
  local rt_res
  rt_res="$(validate_and_install_tree "$rt_stage" "$SYNC_DATA_DIR/synced/rt" "rt" "$since_arg")"
  if (( rt_failed == 0 )); then
    append_sync_log "INFO synced source=rt status=ok $rt_res"
  elif (( rt_failed < ${#rt_subdirs[@]} )); then
    append_sync_log "INFO synced source=rt status=partial $rt_res"
  fi

  # 2. Sync VPN
  if ! rsync_tree "$TOWER_VPN_DIR" "$vpn_stage"; then
    append_sync_log "ERROR sync_failed source=vpn"
    had_error=1
  else
    local vpn_res
    vpn_res="$(validate_and_install_tree "$vpn_stage" "$SYNC_DATA_DIR/synced/vpn" "vpn" "$since_arg")"
    append_sync_log "INFO synced source=vpn $vpn_res"
  fi

  # 3. Sync Web's atomically published UTC snapshots, excluding in-progress writes.
  # The probe returns 1 for an absent directory or >=2 for SSH failure.
  local web_probe_rc=0
  (cd "$stage_root" && "$SYNC_SSH_BIN" "${SSH_OPTS[@]}" \
    -o ControlMaster=auto -o ControlPersist=60 \
    -o "ControlPath=$SSH_CONTROL_PATH" "$TOWER_SSH_TARGET" \
    "test -d '$TOWER_WEB_DIR'") >/dev/null 2>&1 || web_probe_rc=$?
  if (( web_probe_rc == 0 )); then
    if ! rsync_tree "$TOWER_WEB_DIR" "$web_stage" --exclude='.web.*'; then
      append_sync_log "ERROR sync_failed source=web"
      had_error=1
    else
      local web_res
      web_res="$(validate_and_install_tree "$web_stage" "$SYNC_DATA_DIR/synced/web" "web" "$since_arg")"
      append_sync_log "INFO synced source=web $web_res"
    fi
  elif (( web_probe_rc == 1 )); then
    append_sync_log "INFO source=web status=absent"
  else
    append_sync_log "ERROR ssh_probe_failed source=web rc=$web_probe_rc"
    had_error=1
  fi

  # 4. Deduplicated missing-day alerting (#30-ops)
  check_missing_days_dedup

  cleanup_active_stage_root

  if (( had_error != 0 )); then
    return 1
  fi
  return 0
}

write_valid_rt_envelope() {
  local path="$1"
  local utc_date="$2"
  local boot_s="$3"
  local cap_s="$4"
  cat > "$path" <<EOF
{
  "schema_version": 1,
  "collector": "tower-rt-v1",
  "capture_mode": "hourly",
  "captured_unix_s": $cap_s,
  "utc_date": "$utc_date",
  "local_date": "$utc_date",
  "boot_unix_s": $boot_s,
  "build_commit": "8de6a860e13e",
  "host": {"container": "rusty-transmission"},
  "rt": {
    "meta": {"schema_version": 1, "privacy_profile": "vpn_netns", "build_commit": "8de6a860e13e", "boot_unix_s": $boot_s, "captured_unix_s": $cap_s},
    "process": {}, "reactor_disk": {}, "transport": {}, "swarm": {}, "discovery": {}, "network_privacy": {}, "rpc": {}
  }
}
EOF
}

write_valid_rt_raw() {
  local path="$1"
  local boot_s="$2"
  local cap_s="$3"
  cat > "$path" <<EOF
{
  "meta": {"schema_version": 1, "privacy_profile": "vpn_netns", "build_commit": "8de6a860e13e", "boot_unix_s": $boot_s, "captured_unix_s": $cap_s},
  "process": {}, "reactor_disk": {}, "transport": {}, "swarm": {}, "discovery": {}, "network_privacy": {}, "rpc": {}
}
EOF
}

run_selftest() {
  local tmpdir="$1"
  if [[ ! -d "$tmpdir" ]]; then
    echo "ERROR: selftest tmpdir does not exist: $tmpdir" >&2
    exit 2
  fi
  local work="$tmpdir/work"
  rm -rf "$work"
  mkdir -p "$work"

  local pass=0
  local fail=0

  local remote="$work/remote"
  local local_dir="$work/local"
  local mock_bin="$work/bin"
  mkdir -p "$remote/rt/snapshots/utc-2026-12-25" "$remote/rt/daily-utc" "$remote/rt/daily-rt-raw" "$remote/vpn" "$remote/web" "$local_dir" "$mock_bin"
  printf '{"legacy":true}\n' > "$local_dir/2026-12-26.json"
  printf 'tower.local ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIMockKey\n' > "$work/known_hosts"

  # Mock ssh & rsync that record invoked flags and copy from $work/remote
  cat > "$mock_bin/mock-ssh" <<EOF
#!/usr/bin/env bash
printf '%s\n' "\$*" >> "$work/ssh_calls.log"
# Last arg is remote command: test -d '...'
if [[ "\$*" == *"test -d"* ]]; then
  if [[ -d "$remote/web" && ! -f "$work/hide_web" ]]; then
    exit 0
  fi
  exit 1
fi
exit 0
EOF
  chmod +x "$mock_bin/mock-ssh"

  cat > "$mock_bin/mock-rsync" <<EOF
#!/usr/bin/env bash
printf '%s\n' "\$*" >> "$work/rsync_calls.log"
src=""
dst=""
while (( \$# > 0 )); do
  case "\$1" in
    -e|--timeout=*)
      if [[ "\$1" == "-e" ]]; then shift 2; else shift; fi
      ;;
    -*)
      shift
      ;;
    *)
      if [[ -z "\$src" ]]; then src="\$1"; else dst="\$1"; fi
      shift
      ;;
  esac
done
src_path="\${src#*:}"
src_path="\${src_path%/}"
dst_path="\${dst%/}"
# Map remote paths to $remote
mapped=""
case "\$src_path" in
  /mnt/user/appdata/rusty-rt-telemetry/*)
    sub="\${src_path#/mnt/user/appdata/rusty-rt-telemetry/}"
    mapped="$remote/rt/\$sub"
    ;;
  /mnt/user/appdata/rusty-vpn-telemetry)
    mapped="$remote/vpn"
    ;;
  /mnt/user/appdata/rusty-web-telemetry)
    mapped="$remote/web"
    ;;
  *)
    exit 23
    ;;
esac
mkdir -p "\$dst_path"
cp -R "\$mapped/." "\$dst_path/"
EOF
  chmod +x "$mock_bin/mock-rsync"

  # Populate remote fixtures: 2026-12-24 and 2026-12-26 (2026-12-25 missing!)
  write_valid_rt_envelope "$remote/rt/daily-utc/2026-12-24.json" "2026-12-24" "1798100000" "1798150000"
  write_valid_rt_envelope "$remote/rt/daily-utc/2026-12-26.json" "2026-12-26" "1798200000" "1798336797"
  write_valid_rt_envelope "$remote/rt/snapshots/utc-2026-12-25/rt-1798250000-boot1798100000-8de6a860e13e-local2026-12-25-hourly.json" "2026-12-25" "1798100000" "1798250000"
  write_valid_rt_raw "$remote/rt/daily-rt-raw/2026-12-26.json" "1798200000" "1798336797"
  printf '{"vpn_up":true}\n' > "$remote/vpn/2026-12-26.json"
  printf '{"web_requests":42}\n' > "$remote/web/2026-12-26.json"

  # Test 1 & 2: verified SSH options + backfill sync of RT+VPN+Web + legacy untouched
  echo "[selftest 1] verified SSH options (StrictHostKeyChecking=yes, BatchMode=yes, UserKnownHostsFile)"
  echo "[selftest 2] backfill sync of RT+VPN+Web preserving legacy 2026-12-26.json"
  if (
    export SYNC_DATA_DIR="$local_dir"
    export TOWER_SSH_TARGET="secretuser@secret.tower.lan"
    export TOWER_KNOWN_HOSTS="$work/known_hosts"
    export SYNC_RSYNC_BIN="$mock_bin/mock-rsync"
    export SYNC_SSH_BIN="$mock_bin/mock-ssh"
    export SYNC_TODAY_OVERRIDE="2026-12-27"
    BACKFILL=1
    run_sync
  ); then
    if grep -q -- "StrictHostKeyChecking=yes" "$work/rsync_calls.log" \
      && grep -q -- "BatchMode=yes" "$work/rsync_calls.log" \
      && grep -q -- "UserKnownHostsFile=$work/known_hosts" "$work/rsync_calls.log" \
      && grep -q -- "-o StrictHostKeyChecking=yes" "$work/ssh_calls.log"; then
      pass=$((pass + 1))
    else
      echo "FAIL [selftest 1]: SSH/rsync security options missing" >&2
      fail=$((fail + 1))
    fi

    if [[ -f "$local_dir/synced/rt/daily-utc/2026-12-26.json" \
      && -f "$local_dir/synced/rt/daily-rt-raw/2026-12-26.json" \
      && -f "$local_dir/synced/rt/snapshots/utc-2026-12-25/rt-1798250000-boot1798100000-8de6a860e13e-local2026-12-25-hourly.json" \
      && -f "$local_dir/synced/vpn/2026-12-26.json" \
      && -f "$local_dir/synced/web/2026-12-26.json" ]] \
      && [[ "$(cat "$local_dir/2026-12-26.json")" == '{"legacy":true}' ]]; then
      pass=$((pass + 1))
    else
      echo "FAIL [selftest 2]: synced files missing or legacy file modified" >&2
      fail=$((fail + 1))
    fi
  else
    echo "FAIL [selftest 1/2]: run_sync failed" >&2
    fail=$((fail + 2))
  fi

  # Test 3: rejection of invalid/IP-leaking JSON preserving prior good file
  echo "[selftest 3] rejection of IP-leaking JSON preserves prior good file"
  local before_good_sha
  before_good_sha="$(cksum "$local_dir/synced/rt/daily-utc/2026-12-26.json" | awk '{print $1":"$2}')"
  cat > "$remote/rt/daily-utc/2026-12-26.json" <<'EOF'
{"schema_version":1,"captured_unix_s":1798339999,"boot_unix_s":1798200000,"build_commit":"8de6a860e13e","rt":{"meta":{"schema_version":1,"build_commit":"8de6a860e13e","boot_unix_s":1798200000,"captured_unix_s":1798339999,"privacy_profile":"10.0.0.5"},"process":{},"reactor_disk":{},"transport":{},"swarm":{},"discovery":{},"network_privacy":{},"rpc":{}}}
EOF
  if (
    export SYNC_DATA_DIR="$local_dir"
    export TOWER_SSH_TARGET="secretuser@secret.tower.lan"
    export TOWER_KNOWN_HOSTS="$work/known_hosts"
    export SYNC_RSYNC_BIN="$mock_bin/mock-rsync"
    export SYNC_SSH_BIN="$mock_bin/mock-ssh"
    export SYNC_TODAY_OVERRIDE="2026-12-27"
    BACKFILL=0
    run_sync
  ); then
    local after_good_sha
    after_good_sha="$(cksum "$local_dir/synced/rt/daily-utc/2026-12-26.json" | awk '{print $1":"$2}')"
    if [[ "$before_good_sha" == "$after_good_sha" ]] && ls "$local_dir/.telemetry-rejected/"rejected-*.json >/dev/null 2>&1; then
      pass=$((pass + 1))
    else
      echo "FAIL [selftest 3]: prior good file overwritten or rejection diag missing" >&2
      fail=$((fail + 1))
    fi
  else
    echo "FAIL [selftest 3]: run_sync failed" >&2
    fail=$((fail + 1))
  fi

  # Test 4: deduplicated missing-day alerting across consecutive runs
  echo "[selftest 4] deduplicated missing-day alerting across consecutive runs"
  local warn_count
  warn_count="$(grep -c 'WARN missing_prior_days=' "$local_dir/telemetry-sync.log" || true)"
  if [[ "$warn_count" == "1" ]] \
    && grep -q 'WARN missing_prior_days=2026-12-25' "$local_dir/telemetry-sync.log" \
    && [[ -f "$local_dir/.missing-days-alerted.json" ]]; then
    pass=$((pass + 1))
  else
    echo "FAIL [selftest 4]: expected exactly 1 WARN missing_prior_days=2026-12-25, got count=$warn_count" >&2
    fail=$((fail + 1))
  fi

  # Test 5: zero credential/hostname/IP leaks in logs and diagnostics
  echo "[selftest 5] zero credential/hostname/IP leaks in logs and diagnostics"
  if ! grep -E -q 'secretuser|secret\.tower\.lan|10\.0\.0\.5' "$local_dir/telemetry-sync.log" "$local_dir/.telemetry-rejected/"*; then
    pass=$((pass + 1))
  else
    echo "FAIL [selftest 5]: sensitive string leaked into log or rejected diagnostic" >&2
    fail=$((fail + 1))
  fi

  # Test 6: SSH failure on the optional web probe stays distinguishable.
  echo "[selftest 6] SSH web-probe failure surfaces error & leaves no staging dirs"
  cat > "$mock_bin/mock-ssh-probe-fail" <<'EOF'
#!/usr/bin/env bash
case "$*" in
  *-MNf*) exit 0 ;;
  *"-O exit"*) exit 0 ;;
  *"test -d"*) exit 255 ;;
  *) exit 0 ;;
esac
EOF
  chmod +x "$mock_bin/mock-ssh-probe-fail"
  if (
    export SYNC_DATA_DIR="$local_dir"
    export TOWER_SSH_TARGET="secretuser@secret.tower.lan"
    export TOWER_KNOWN_HOSTS="$work/known_hosts"
    export SYNC_RSYNC_BIN="$mock_bin/mock-rsync"
    export SYNC_SSH_BIN="$mock_bin/mock-ssh-probe-fail"
    export SYNC_TODAY_OVERRIDE="2026-12-27"
    BACKFILL=0
    run_sync
  ); then
    echo "FAIL [selftest 6]: expected non-zero exit when web SSH probe fails" >&2
    fail=$((fail + 1))
  else
    cleanup_active_stage_root
    if grep -q 'ERROR ssh_probe_failed source=web rc=255' "$local_dir/telemetry-sync.log" \
      && [[ -z "$(find "$local_dir" -maxdepth 1 -name '.sync-stage.*' -print -quit)" ]]; then
      pass=$((pass + 1))
    else
      echo "FAIL [selftest 6]: missing web-probe log or leftover staging dir" >&2
      fail=$((fail + 1))
    fi
  fi

  # Test 7: bounded SSH preflight failure is sanitized and cleans staging.
  echo "[selftest 7] SSH preflight failure surfaces a fixed class & leaves no staging dirs"
  cat > "$mock_bin/mock-ssh-fail" <<'EOF'
#!/usr/bin/env bash
exit 255
EOF
  chmod +x "$mock_bin/mock-ssh-fail"
  if (
    export SYNC_DATA_DIR="$local_dir"
    export TOWER_SSH_TARGET="secretuser@secret.tower.lan"
    export TOWER_KNOWN_HOSTS="$work/known_hosts"
    export SYNC_RSYNC_BIN="$mock_bin/mock-rsync"
    export SYNC_SSH_BIN="$mock_bin/mock-ssh-fail"
    export SYNC_TODAY_OVERRIDE="2026-12-27"
    BACKFILL=0
    run_sync
  ); then
    echo "FAIL [selftest 7]: expected non-zero exit when SSH preflight fails" >&2
    fail=$((fail + 1))
  else
    if grep -q 'ERROR ssh_preflight_failed class=connection' "$local_dir/telemetry-sync.log" \
      && [[ -z "$(find "$local_dir" -maxdepth 1 -name '.sync-stage.*' -print -quit)" ]]; then
      pass=$((pass + 1))
    else
      echo "FAIL [selftest 7]: missing sanitized preflight log or leftover staging dir" >&2
      fail=$((fail + 1))
    fi
  fi

  rm -rf "$work"
  echo "SELFTEST RESULT: $pass passed, $fail failed"
  if (( fail > 0 )); then
    return 1
  fi
  return 0
}

if [[ -n "$SELFTEST_DIR" ]]; then
  run_selftest "$SELFTEST_DIR"
else
  run_sync
fi

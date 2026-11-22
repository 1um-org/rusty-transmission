#!/usr/bin/env bash
# RW-19c wave 2, stage W0 (A106): base runs and named mutations, run INSIDE the dev container:
#   COMPOSE_PROJECT_NAME=swa scripts/dev.sh bash docs/audit/batches/A106/rw19c-w0-mutate.sh pass
#   COMPOSE_PROJECT_NAME=swa scripts/dev.sh bash docs/audit/batches/A106/rw19c-w0-mutate.sh mutations
# pass: the new goldens 3 times (2 default threads, 1 --test-threads=1) -> RW-19c-W0-pass.log
# mutations: each mutation applied alone to the base product file, its golden run, reverted -> RW-19c-W0-mutations.log
# A run counts as killed when cargo test exits non-zero without a compile error (exit 124 = outer timeout, MW3 hangs by design).
set -u
cd "$(dirname "${BASH_SOURCE[0]}")/../../../.."
D=docs/audit/batches/A106
S=crates/libtransmission/src
G=tests::rw19c_wave2_regress
# The worktree's .git file points at the host path, which the container does not mount: git does not work in here. The three
# product files are therefore saved before the loop and restored with cp; the host runs `git status` / `git checkout -- <file>`
# afterwards (the script ends with a diff against the saved copies as proof).
B=$D/.w0-orig; mkdir -p "$B"
for p in session.rs tr_lpd.rs rpcimpl.rs; do cp "$S/$p" "$B/$p"; done
restore() { cp "$B/$(basename "$1")" "$1"; }

if [ "${1:-}" = pass ]; then
  L=$D/RW-19c-W0-pass.log; : >"$L"
  for run in 1 2 3; do
    extra=""; [ $run = 3 ] && extra="--test-threads=1"
    echo "=== base run $run ($extra) ===" | tee -a "$L"
    cargo test -p libtransmission --lib $G -- $extra >>"$L" 2>&1; rc=$?
    echo "=== base run $run rc=$rc ===" | tee -a "$L"
  done
  grep -E "^test result|=== base" "$L"
  exit 0
fi

L=$D/RW-19c-W0-mutations.log; : >"$L"
# id|file|line|old|new|test filter|timeout seconds
MUTS=(
'MW1a|session.rs|4043|Some(tor) => tor.clamp(TR_DOWN, byte_count)|Some(_) => 0|rw19c_w2_fetch_tagged_with_live_torrent_completes|600'
'MW1b|session.rs|4040|bandwidth_share(torrent_id)|bandwidth_share(torrent_id + 1)|rw19c_w2_fetch_tagged_with_live_torrent_completes|600'
'MW2|session.rs|4043|None => 0|None => byte_count|rw19c_w2_fetch_tagged_with_unknown_torrent_never_admits_bytes|600'
'MW3|session.rs|4082|shim::time_now()|0|bug54SessionCloseReturnsAtWebDeadlineWithSilentTracker|120'
'MW4|session.rs|4000|return Some(addr.display_name__2());|return None;|rw19c_w2_fetch_binds_to_session_bind_address_v4|600'
'MW4b|session.rs|4020|return Some(addr.display_name__2());|return None;|rw19c_w2_fetch_binds_to_session_bind_address_v6|600'
'MW5a|tr_lpd.rs|1198|self.mediator_mut().setNextAnnounceTime(info_hash_string, next_announce_after);||rw19c_w2_lpd_announce_reaches_owned_mediator|600'
'MW5b|tr_lpd.rs|1100|if !self.mediator().allowsLPD() {|if self.mediator().allowsLPD() {|rw19c_w2_lpd_announce_reaches_owned_mediator|600'
'MR1|rpcimpl.rs|346|tor = torrents.get(id);|tor = torrents.get(id + 1);|rw19c_w2_rpc_torrent_ids_by_id_hash_and_all|600'
'MR2|rpcimpl.rs|355|tor = torrents.get__4(val);|tor = std::ptr::null_mut();|rw19c_w2_rpc_torrent_ids_by_id_hash_and_all|600'
'MR3|rpcimpl.rs|372|torrents_vec = torrents.get_all();|torrents_vec = Vec::new();|rw19c_w2_rpc_torrent_ids_by_id_hash_and_all|600'
'MR4|rpcimpl.rs|889|removedSince(cutoff)|removedSince(cutoff + 1_000_000)|rw19c_w2_rpc_recently_active_reports_removed_id|600'
)
killed=0; total=0
for m in "${MUTS[@]}"; do
  IFS='|' read -r id file line old new filt tmo <<<"$m"
  f=$S/$file
  total=$((total+1))
  echo "##### $id $f:$line  '$old' -> '$new'  (test filter $filt)" | tee -a "$L"
  restore "$f"
  OLD="$old" NEW="$new" L="$line" perl -pi -e 'if ($. == $ENV{L}) { $o = quotemeta($ENV{OLD}); s/$o/$ENV{NEW}/ or die "mutation text not on the line\n" }' "$f" || { echo "RESULT $id: NOT APPLIED" | tee -a "$L"; restore "$f"; continue; }
  diff -U0 "$B/$(basename "$f")" "$f" | tee -a "$L"
  timeout "$tmo" cargo test -p libtransmission --lib "$filt" -- --test-threads=1 >"$D/.w0-mut.tmp" 2>&1; rc=$?
  tail -40 "$D/.w0-mut.tmp" >>"$L"
  if grep -q "error\[E\|could not compile" "$D/.w0-mut.tmp"; then verdict="NOT KILLED (compile error)"
  elif [ $rc = 124 ]; then verdict="KILLED (timeout 124)"; killed=$((killed+1))
  elif [ $rc != 0 ]; then verdict="KILLED (rc=$rc)"; killed=$((killed+1))
  else verdict="NOT KILLED (tests passed)"; fi
  echo "failing: $(grep -E '^test .* FAILED|panicked at|SIGABRT|signal' "$D/.w0-mut.tmp" | head -3 | tr '\n' ' ')" | tee -a "$L"
  echo "RESULT $id: $verdict" | tee -a "$L"
  restore "$f"
done
rm -f "$D/.w0-mut.tmp"
echo "SUMMARY killed $killed/$total" | tee -a "$L"
for p in session.rs tr_lpd.rs rpcimpl.rs; do cmp "$B/$p" "$S/$p" && echo "restored: $p identical to the saved base"; done | tee -a "$L"
rm -rf "$B"

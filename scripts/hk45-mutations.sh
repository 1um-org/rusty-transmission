#!/usr/bin/env bash
# HK-45: re-run the named RW-19 / RW-19b mutations of the goldens HK-45 touched, on the current tree, and check each is killed.
# Runs INSIDE the Linux dev container (a mutated session may crash; never on the macOS host):
#   scripts/dev.sh bash /w/scripts/hk45-mutations.sh [BASE] [M2 M2b ...]      (no ids: BASE and every mutation)
# Per mutation: copy the source file aside, apply the edit (python, exact/regex, count checked), run the named test filter,
# restore the file (cmp-checked), classify: killed = rc != 0, a "test result: FAILED" line, and no compile error.
# Logs: ci-logs/B111-hk45-mut-<id>.log (+ .rc); summary line per mutation in ci-logs/B111-hk45-mutations.log.
# The mutations are the base mutations of docs/audit/batches/A88/S0-mutations.md and A92 (S0, S1) re-expressed on the
# current code (the base text of several moved in RW-19 S3/S4/S6 and RW-19b S1/S7a); the killing test is the golden named there.
set -u
cd /w || exit 2
P=${HK45_LOGP:-B111-hk45}  # log name prefix (the review re-run uses B111-hk45r)
SUM=/w/ci-logs/${P}-mutations.log
BK=/tmp/hk45-mut-backup; mkdir -p "$BK"
SRC=crates/libtransmission/src

mutate() { # id file python-expression-body (uses t = text, helpers sub1, mvline)
  python3 -I - "$1" "$2" <<'PY'
import re, sys
mid, path = sys.argv[1], sys.argv[2]
t = open(path).read()
def sub1(old, new, rx=False, flags=re.S):
    global t
    if rx:
        n = len(re.findall(old, t, flags))
        assert n == 1, (mid, 'regex matched %d times' % n, old)
        t = re.sub(old, lambda m: m.expand(new) if '\\' in new else new, t, count=1, flags=flags)
    else:
        assert t.count(old) == 1, (mid, 'text found %d times' % t.count(old), old)
        t = t.replace(old, new)
SEP = r'((?:\s*//[^\n]*)*\s*)'  # whitespace and comment lines between two statements
A = r'tr_session::setSettings__2\(this, tr_session__Settings::new__2\(settings\), force\);'
B = r'tr_session_alt_speeds::load\(std::ptr::addr_of_mut!\(\(\*this\)\.alt_speeds_\), tr_session_alt_speeds__Settings::new__2\(settings\)\);'
RPC = r'let rpc_server = \(\*this\)\.rpc_server_\.as_deref_mut\(\)\.unwrap\(\);\s*if rpc_server\.load\(tr_rpc_server__Settings::new__2\(settings\)\) \{\s*rpc_server\.start\(\);\s*\}'
if mid == 'M2':    # alt-speeds load above setSettings__2
    sub1('(' + A + ')' + SEP + '(' + B + ')', r'\3\2\1', rx=True)
elif mid == 'M2b': # rpc-server load above the alt-speeds load
    sub1('(' + B + ')' + SEP + '(' + RPC + ')', r'\3\2\1', rx=True)
elif mid == 'M2c': # `settings_ = settings` below the forced set_active__2 in load
    F = r'Self::set_active__2\(this, \(\*this\)\.settings_\.is_active, tr_session_alt_speeds__ChangeReason::LoadSettings, true\);'
    sub1(r'\(\*this\)\.settings_ = settings;', '', rx=True)
    sub1('(' + F + ')', r'\1 (*this).settings_ = settings;', rx=True)
elif mid == 'M5':  # the set_location move closure queued instead of run inline
    sub1('            tr_torrent::set_location_in_session_thread(session_p.get(), id, &loc, move_from_old_path, state_p);\n        }, move || {',
         '            unsafe { tr_session::queue_session_thread(session_p.get(), move || { tr_torrent::set_location_in_session_thread(session_p.get(), id, &loc, move_from_old_path, state_p); }); }\n        }, move || {')
elif mid in ('X1', 'M5c'):  # the TR_LOC_MOVING store removed
    # two identical stores: M5c = the one in set_location_by_id (second, the caller's thread; the old M5b site moved here at RW-19 S4, A88-S4-mutations.log:6-7);
    # X1 extra, unreached: the move_from_old_path=true store in set_location_in_session_thread (first, torrent.rs:5412), no golden passes true
    S = 'state.store(TR_LOC_MOVING as i32, std::sync::atomic::Ordering::SeqCst);'
    assert t.count(S) == 2, (mid, t.count(S))
    i = t.index(S) if mid == 'X1' else t.index(S, t.index(S) + 1)
    t = t[:i] + 'let _ = state;' + t[i + len(S):]
elif mid == 'M7':  # rpcNotify above the setter loop in sessionSet
    N = r'unsafe \{ tr_session::rpcNotify\(session, TR_RPC_SESSION_CHANGED, std::ptr::null_mut\(\)\) \};'
    sub1(N, '', rx=True)
    sub1(r'(let mut res = Ok\(tr_variant__Map::new\(\)\);)', r'\1 unsafe { tr_session::rpcNotify(session, TR_RPC_SESSION_CHANGED, std::ptr::null_mut()) };', rx=True)
elif mid == 'M32a':  # set_weekdays: field write below update_scheduler
    sub1(r'(self\.settings_\.use_on_these_weekdays = days\.0 as usize;)(\s*(?://\|[^\n]*\n\s*)*)self\.update_scheduler\(\)',
         r'let d = self.update_scheduler(); \1 d', rx=True)
elif mid == 'M32b':  # apply removed at the tr_sessionSetAltSpeedDay site
    sub1('let d = (*session).alt_speeds_.set_weekdays_decide(days);', 'let d: Option<bool> = { let _ = (*session).alt_speeds_.set_weekdays_decide(days); None };')
elif mid == 'M32c':  # tr_sessionUseAltSpeed's set_active queued
    sub1('    unsafe { tr_session_alt_speeds::set_active__2(std::ptr::addr_of_mut!((*session).alt_speeds_), enabled, tr_session_alt_speeds__ChangeReason::User, false) };',
         '    unsafe { let sp = session as usize; tr_session::queue_session_thread(session, move || { let session = sp as *mut tr_session; tr_session_alt_speeds::set_active__2(std::ptr::addr_of_mut!((*session).alt_speeds_), enabled, tr_session_alt_speeds__ChangeReason::User, false); }); };')
elif mid == 'M32d':  # tr_sessionUseAltSpeed's reason Scheduler instead of User (by_user false)
    sub1('tr_session_alt_speeds::set_active__2(std::ptr::addr_of_mut!((*session).alt_speeds_), enabled, tr_session_alt_speeds__ChangeReason::User, false) };',
         'tr_session_alt_speeds::set_active__2(std::ptr::addr_of_mut!((*session).alt_speeds_), enabled, tr_session_alt_speeds__ChangeReason::Scheduler, false) };')
elif mid == 'M32e':  # record write removed in check_scheduler_decide_
    sub1('            self.scheduler_set_is_active_to_ = Some(active);\n', '')
elif mid == 'M32f':  # check_scheduler call removed from on_now_timer
    sub1('let d = (*this).alt_speeds_.check_scheduler_decide_();', 'let d: Option<bool> = None;')
elif mid == 'M32g':  # apply removed at on_now_timer
    sub1('let d = (*this).alt_speeds_.check_scheduler_decide_();\n            if let Some(a) = d {', 'let d = (*this).alt_speeds_.check_scheduler_decide_();\n            if let Some(a) = d.filter(|_| false) {')
elif mid == 'M32h':  # load's forced set_active__2 above update_scheduler
    U = r'let d = \(\*this\)\.update_scheduler\(\);'
    F = r'Self::set_active__2\(this, \(\*this\)\.settings_\.is_active, tr_session_alt_speeds__ChangeReason::LoadSettings, true\);'
    sub1('(' + U + r')(.*?)(' + F + ')', r'\3 \1\2', rx=True)
elif mid == 'M32i':  # scheduler apply moved below the forced call in load
    I = r'if let Some\(a\) = d \{\s*Self::set_active__2\(this, a, tr_session_alt_speeds__ChangeReason::Scheduler, false\);\s*\}'
    F = r'Self::set_active__2\(this, \(\*this\)\.settings_\.is_active, tr_session_alt_speeds__ChangeReason::LoadSettings, true\);'
    sub1('(' + I + ')' + SEP + '(' + F + ')', r'\3\2\1', rx=True)
else:
    sys.exit('unknown mutation ' + mid)
open(path, 'w').write(t)
PY
}

declare -A FILE=( [M2]=session.rs [M2b]=session.rs [M2c]=session_alt_speeds.rs [M5]=torrent.rs [X1]=torrent.rs [M5c]=torrent.rs
  [M7]=rpcimpl.rs [M32a]=session_alt_speeds.rs [M32b]=session.rs [M32c]=session.rs [M32d]=session.rs [M32e]=session_alt_speeds.rs
  [M32f]=session.rs [M32g]=session.rs [M32h]=session_alt_speeds.rs [M32i]=session_alt_speeds.rs )
declare -A FILT=( [M2]=rw19_session_set_alt_callback_sees_new_limit_old_rpc [M2b]=rw19_session_set_alt_callback_sees_new_limit_old_rpc
  [M2c]=rw19_session_set_alt_callback_sees_new_limit_old_rpc [M5]=rw19_set_location_on_session_thread_is_inline
  [X1]=rw19_g5c_set_location_move_from_old_path_true [M5c]=rw19_set_location_off_thread_stores_moving
  [M7]=rw19_rpc_session_set_notifies_after_setters [M32a]=rw19b_ [M32b]=rw19b_ [M32c]=rw19b_ [M32d]=rw19b_ [M32e]=rw19b_
  [M32f]=rw19b_ [M32g]=rw19b_ [M32h]=rw19b_ [M32i]=rw19b_ )
ALL="M2 M2b M2c M5 X1 M5c M7 M32a M32b M32c M32d M32e M32f M32g M32h M32i"

run_one() { # id filter  -> sets rc, failed list
  local id=$1 filt=$2 log=/w/ci-logs/${P}-mut-$1.log
  cargo test -p libtransmission --lib -- "tests::rw18_regress::$filt" >"$log" 2>&1; rc=$?
  echo "$rc" >"$log.rc"
}

[ $# -gt 0 ] || set -- BASE $ALL
status=0
for id in "$@"; do
  if [ "$id" = BASE ]; then
    run_one BASE ""
    res=$([ "$rc" -eq 0 ] && echo PASS || echo "FAIL(unexpected)")
    printf '%s\trc=%s\t%s\tcargo test -p libtransmission --lib -- tests::rw18_regress::\t%s\n' BASE "$rc" "$res" "$(grep -m1 '^test result' /w/ci-logs/${P}-mut-BASE.log)" | tee -a "$SUM"
    [ "$rc" -eq 0 ] || status=1
    continue
  fi
  f=$SRC/${FILE[$id]:-}; filt=${FILT[$id]:-}
  [ -n "${FILE[$id]:-}" ] || { echo "unknown id $id"; status=1; continue; }
  cp "$f" "$BK/$id.orig" || { status=1; continue; }
  if ! mutate "$id" "$f" 2>"/w/ci-logs/${P}-mut-$id.apply.log"; then
    cp "$BK/$id.orig" "$f"; printf '%s\tAPPLY-FAILED (see ci-logs/%s-mut-%s.apply.log)\n' "$id" "$P" "$id" | tee -a "$SUM"; status=1; continue
  fi
  diff "$BK/$id.orig" "$f" >"/w/ci-logs/${P}-mut-$id.diff"
  run_one "$id" "$filt"
  cp "$BK/$id.orig" "$f"; cmp -s "$BK/$id.orig" "$f" || { echo "RESTORE FAILED for $f"; status=1; }
  log=/w/ci-logs/${P}-mut-$id.log
  failed=$(grep -E '^test .* FAILED$' "$log" | sed -E 's/^test tests::rw18_regress::([^ ]+).*/\1/' | tr '\n' ' ')
  if [ "$rc" -ne 0 ] && grep -q '^test result: FAILED' "$log" && ! grep -q '^error\(\[\|:\) could not compile\|^error\[' "$log"; then res=KILLED; else res="NOT-KILLED"; status=1; fi
  printf '%s\trc=%s\t%s\tcargo test -p libtransmission --lib -- tests::rw18_regress::%s\tfailed: %s\n' "$id" "$rc" "$res" "$filt" "$failed" | tee -a "$SUM"
done
exit $status

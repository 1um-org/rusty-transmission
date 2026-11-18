#!/bin/sh
# Rusty Transmission container entrypoint (D-201). Runs as the unprivileged image user; needs no root.
#
#   (no args) or option args  -> transmission-daemon -f -g /config [args]
#   anything else             -> exec "$@"   (e.g. `docker run IMAGE transmission-remote ...`)
#
# First start (no /config/settings.json): container defaults are written.
# PUID/PGID set and different from the running uid/gid: exit 1, use --user (equal values are accepted).
# Every start: TR_SETTING_<KEY> and TRANSMISSION_RPC_USERNAME/PASSWORD override settings.json.
# A value of the wrong type for a key (a boolean key that is not true/false, a number key that is not a number, a malformed array or object) is an error.
set -eu

CONFIG_DIR=/config
SETTINGS="$CONFIG_DIR/settings.json"

die() { echo "entrypoint: $*" >&2; exit 1; }

# Not the daemon: run the given command as is.
if [ "$#" -gt 0 ]; then
  case "$1" in
    -*) ;;
    *) exec "$@" ;;
  esac
fi

# PUID/PGID (linuxserver style) are not supported: the image never starts as root and cannot remap its user (D-5070).
# Equal values are accepted; a different value is an error that points to --user.
if { [ -n "${PUID:-}" ] && [ "$PUID" != "$(id -u)" ]; } || { [ -n "${PGID:-}" ] && [ "$PGID" != "$(id -g)" ]; }; then
  die "PUID/PGID are not supported (this container runs as uid $(id -u), gid $(id -g) and never starts as root); use docker run --user <uid>:<gid> (or user: in compose) instead, with /config, /downloads and /watch owned by that uid"
fi

[ -d "$CONFIG_DIR" ] && [ -w "$CONFIG_DIR" ] \
  || die "$CONFIG_DIR is not a writable directory for uid $(id -u); chown it or use --user"

if [ ! -e "$SETTINGS" ]; then
  umask 077
  cat > "$SETTINGS" <<'JSON'
{
  "rpc-bind-address": "0.0.0.0",
  "rpc-whitelist-enabled": false,
  "rpc-host-whitelist-enabled": false,
  "download-dir": "/downloads/complete",
  "incomplete-dir": "/downloads/incomplete",
  "incomplete-dir-enabled": true,
  "watch-dir": "/watch",
  "watch-dir-enabled": true,
  "peer-port": 51413,
  "umask": "002"
}
JSON
fi

# The file can hold the RPC password in plain text until the daemon salts and saves it: keep it private to this user.
# Done before any secret is written. (Not an error when it cannot be changed, e.g. a read-only single-file mount.) The daemon's own saves use its umask setting.
chmod 0600 "$SETTINGS" 2>/dev/null || true

# ---- env overrides -------------------------------------------------------------------------
# `transmission-daemon -d` lists every key in snake_case; settings.json written by the daemon uses
# dashes for most keys and snake_case for some, and still accepts legacy names. A key present in
# the file under another spelling would beat the one written here, so every spelling is removed first.
# Write one settings key. $1 = key (snake_case), $2 = raw value, $3 = "string" to force a string value.
set_key() {
  case "$1" in
    cache_size_mib) legacy=cache-size-mb ;;
    peer_socket_diffserv) legacy=peer-socket-tos ;;
    *) legacy=$1 ;;
  esac
  tmp=$(mktemp "$CONFIG_DIR/.settings.XXXXXX")
  # The value goes through the environment (V), not argv: argv is readable by any user through /proc and ps.
  if [ "$3" = string ]; then conv='$ENV.V'; else conv='(try ($ENV.V | fromjson) catch $ENV.V)'; fi
  V="$2" jq --arg k "$1" --arg l "$legacy" \
     "del(.[\$k], .[\$k | gsub(\"_\"; \"-\")], .[\$l]) | .[\$k] = $conv" "$SETTINGS" > "$tmp" \
    || { rm -f "$tmp"; die "cannot update $SETTINGS (invalid JSON?)"; }
  # cat instead of mv: keeps working when settings.json is a single-file bind mount.
  cat "$tmp" > "$SETTINGS" || { rm -f "$tmp"; die "cannot write $SETTINGS (read-only mount?)"; }
  rm -f "$tmp"
}

# Known keys and their default types, from the daemon itself: "<key> <type>" per line.
known=$(transmission-daemon -d -g "$CONFIG_DIR" 2>/dev/null \
  | sed -e '/^[[:space:]]*\/\//d' | jq -r 'to_entries[] | "\(.key) \(.value | type)"') \
  || die "cannot read the daemon's settings list (transmission-daemon -d)"

# Only the upper-case prefix is read; other spellings of it are almost certainly typos, so say so.
env | sed -n 's/^\([Tt][Rr]_[Ss][Ee][Tt][Tt][Ii][Nn][Gg]_[A-Za-z0-9_]*\)=.*/\1/p' | while read -r bad; do
  case "$bad" in TR_SETTING_*) ;; *) echo "entrypoint: warning: $bad is ignored (the prefix must be upper case: TR_SETTING_)" >&2 ;; esac
done

env_keys=$(env | sed -n 's/^\(TR_SETTING_[A-Za-z0-9_]*\)=.*/\1/p')
for var in $env_keys; do
  name=$(printf '%s' "${var#TR_SETTING_}" | tr 'A-Z' 'a-z')
  key=
  if printf '%s\n' "$known" | grep -q "^$name "; then key=$name; fi
  [ -n "$key" ] || die "$var: unknown setting '$name' (see: docker run --rm IMAGE transmission-daemon -d)"
  type=$(printf '%s\n' "$known" | sed -n "s/^$key //p")
  val=$(printenv "$var")
  # Strings stay strings (a numeric-looking user name or path must not turn into a number).
  if [ "$type" = string ]; then
    set_key "$key" "$val" string
  else
    # Booleans and numbers must parse as JSON of that type; anything else the daemon would silently ignore.
    vt=$(V="$val" jq -rn '$ENV.V | try fromjson | type' 2>/dev/null) || vt=
    case "$type" in
      boolean) [ "$vt" = boolean ] || die "$var: expects a boolean (true or false), got '$val'" ;;
      number)  [ "$vt" = number ]  || die "$var: expects a number, got '$val'" ;;
      array|object) [ "$vt" = "$type" ] || die "$var: expects a JSON $type, got '$val'" ;;
    esac
    set_key "$key" "$val" json
  fi
done

if [ -n "${TRANSMISSION_RPC_USERNAME:-}" ] || [ -n "${TRANSMISSION_RPC_PASSWORD:-}" ]; then
  [ -n "${TRANSMISSION_RPC_USERNAME:-}" ] && [ -n "${TRANSMISSION_RPC_PASSWORD:-}" ] \
    || die "set both TRANSMISSION_RPC_USERNAME and TRANSMISSION_RPC_PASSWORD"
  set_key rpc_authentication_required true json
  set_key rpc_username "$TRANSMISSION_RPC_USERNAME" string
  set_key rpc_password "$TRANSMISSION_RPC_PASSWORD" string
fi

exec transmission-daemon -f -g "$CONFIG_DIR" "$@"

#!/bin/sh
# Phase 4 U9a: transmission-remote against an authenticating stand-in server (remote.361, CURLAUTH_ANY).
# Runs inside a container. Usage: lib-curlauth.sh <BIN_DIR> <OUT_DIR>
BIN=$1
OUT=$2
mkdir -p "$OUT/curlauth"
export HOME=/tmp/u9a-home-auth
mkdir -p "$HOME"
port=19091
for mode in none basic digest both ntlm-only; do
  python3 -I /w/tools/difftest/curlauth_server.py $port $mode "$OUT/curlauth/$mode.log" &
  srv=$!
  sleep 1
  timeout 20 "$BIN/transmission-remote" 127.0.0.1:$port -n user:pass -l > "$OUT/curlauth/$mode.out" 2> "$OUT/curlauth/$mode.err"
  echo $? > "$OUT/curlauth/$mode.rc"
  kill $srv 2>/dev/null
  wait $srv 2>/dev/null
  port=$((port + 1))
done
# the C value of CURLAUTH_ANY from this image's curl.h
cat > /tmp/u9a-curlauth.c <<'EOC'
#include <curl/curl.h>
#include <stdio.h>
int main(void) { printf("CURLAUTH_ANY=%lx CURLAUTH_DIGEST_IE=%lx sizeof_long=%zu\n", (unsigned long)CURLAUTH_ANY, (unsigned long)CURLAUTH_DIGEST_IE, sizeof(long)); return 0; }
EOC
cc /tmp/u9a-curlauth.c -o /tmp/u9a-curlauth $(pkg-config --cflags libcurl 2>/dev/null) 2> "$OUT/curlauth/cc.err" && /tmp/u9a-curlauth > "$OUT/curlauth/c-value.txt"
echo done

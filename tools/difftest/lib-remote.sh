#!/bin/sh
# Phase 4 U9a: transmission-remote output and request bodies against a canned RPC server (fmt rows of remote.cc).
# Runs inside a container. Usage: lib-remote.sh <BIN_DIR> <OUT_DIR>
BIN=$1
OUT=$2
mkdir -p "$OUT/remote"
export HOME=/tmp/u9a-home-remote TZ=UTC LC_ALL=C
mkdir -p "$HOME"
cc -shared -fPIC -O1 -o /tmp/u9a-timeshim.so /w/tools/difftest/timeshim.c -ldl || exit 1
port=19200
n=0
for prof in typical edge random; do
  case $prof in typical) N=10 ;; edge) N=18 ;; random) N=12 ;; esac
  python3 -I /w/tools/difftest/remote_stub.py $port $prof "$OUT/remote/$prof.log" &
  srv=$!
  sleep 1
  seen=0
  run() { # args...
    n=$((n + 1))
    tag=$(printf '%s.%03d' $prof $n)
    # shellcheck disable=SC2086
    LD_PRELOAD=/tmp/u9a-timeshim.so timeout 20 "$BIN/transmission-remote" 127.0.0.1:$port "$@" > "$OUT/remote/$tag.out" 2> "$OUT/remote/$tag.err"
    echo "$?" > "$OUT/remote/$tag.rc"
    echo "$*" > "$OUT/remote/$tag.cmd"
    total=$(wc -l < "$OUT/remote/$prof.log")
    tail -n +$((seen + 1)) "$OUT/remote/$prof.log" > "$OUT/remote/$tag.req"
    seen=$total
  }
  n=0
  run -l
  run -j -l
  run -si
  run -j -si
  run -st
  run -j -st
  run -lg
  run -pt
  run --blocklist-update
  id=1
  while [ $id -le $N ]; do
    run -t $id -i
    run -t $id -if
    run -t $id -ip
    run -t $id -it
    run -t $id -ic
    run -t $id -pi
    run -t $id -ids
    id=$((id + 1))
  done
  run -j -t 1 -i
  run -j -t 2 -if
  run -t 1,2,3 -i
  run -t all -l
  run -t 1 -f
  # setters and actions: request bodies
  run -d 100
  run -D
  run -u 2500
  run -U
  run -as
  run -AS
  run -asd 150
  run -asu 75
  run -asc
  run -ASC
  run --alt-speed-time-begin 0905
  run --alt-speed-time-end 2359
  run --alt-speed-days 1-5
  run -e 16
  run -er
  run -ep
  run -et
  run -p 51413
  run -m
  run -M
  run -o
  run -O
  run -x
  run -X
  run -y
  run -Y
  run -w /new/download/dir
  run -c /incomplete
  run -C
  run -gsr 2.5
  run -GSR
  run -gisl 45
  run -GISL
  run -t 1 -sr 1.5
  run -t 1 -sr 0.001
  run -t 1 -srd
  run -t 1 -SR
  run -t 1 -isl 30
  run -t 1 -isld
  run -t 1 -ISL
  run -t 1 -d 77
  run -t 1 -D
  run -t 1 -u 88
  run -t 1 -U
  run -t 1 -pr 12
  run -t 1 -hl
  run -t 1 -HL
  run -t 1 -seq 5
  run -t 1 -SEQ
  run -t 1 -Bh
  run -t 1 -Bn
  run -t 1 -Bl
  run -t 1 -bwg grp1
  run -t 1 -nwg
  run -t 1 -L "a,b c,caf$(printf '\303\251')"
  run -t 1 -s
  run -t 1 -S
  run -t 1 -v
  run -t 1 -r
  run -t 1 -rad
  run -t 1 -td http://tracker.example/announce
  run -t 1 -tr 0
  run -t 1 --move /moved
  run -t 1 --find /found
  run -t 1 --rename newname --path old
  run -t 1 -g 1-3,5
  run -t 1 -G 2
  run -t 1 -ph 1
  run -t 1 -pn 2
  run -t 1 -pl 3
  run -a "magnet:?xt=urn:btih:abcdef0123456789abcdef0123456789abcdef01&dn=x"
  run -a http://example.com/x.torrent
  run -a /w/upstream/tests/utils/assets/bittorrent-v2-test.torrent
  run -a /w/upstream/tests/libtransmission/assets/perfect-pieces.torrent -s
  run -a /nonexistent.torrent
  run -t 1 -j -sr 2
  run -b -l
  run -ne -l
  run --exit
  run -V
  run -h
  run
  run -t 99999 -i
  run -t abc -i
  run -d abc
  run -sr x
  kill $srv 2>/dev/null
  wait $srv 2>/dev/null
  port=$((port + 1))
done
echo done

#!/bin/sh
M=/Users/amartins/Desktop/1um/rusty-transmission; WT=$M/target/wt/C40; R=$M/target/c33root-1
L=; until [ -n "$L" ]; do for s in heavyC1 heavyC2; do mkdir $M/target/$s.lock 2>/dev/null && { L=$M/target/$s.lock; break; }; done; [ -n "$L" ] || perl -e 'sleep 30'; done
echo "slot $L" > $WT/ci-logs/C40G-slot.txt
docker run --rm -i --name C40G-gate-1 -v "$R":/w -v "$M/upstream":/w/upstream:ro -v rusty-transmission-cargo-registry:/usr/local/cargo/registry -w /w -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 -e TMPDIR=/tmp rusty-transmission/dev:latest bash /w/scripts/ci-inner.sh
rc=$?
rmdir $L
exit $rc

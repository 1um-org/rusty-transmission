#!/bin/sh
M=/Users/amartins/Desktop/1um/rusty-transmission; WT=$M/target/wt/C40; R=$M/target/c33root-1
L=; until [ -n "$L" ]; do for s in heavyC1 heavyC2; do mkdir $M/target/$s.lock 2>/dev/null && { L=$M/target/$s.lock; break; }; done; [ -n "$L" ] || perl -e 'sleep 30'; done
docker run --rm -i --name C40G-gate-3 --user $(id -u):$(id -g) -v "$R":/w -v "$M/upstream":/w/upstream:ro -v rusty-transmission-cargo-registry:/cargo -w /w -e HOME=/tmp -e CARGO_HOME=/cargo -e RUSTUP_HOME=/usr/local/rustup -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 -e TMPDIR=/tmp rusty-transmission/dev:latest cargo build --release -p daemon -p utils || { rmdir $L; exit 9; }
cd $R && bash scripts/rpc-diff.sh
rc=$?
rmdir $L
exit $rc

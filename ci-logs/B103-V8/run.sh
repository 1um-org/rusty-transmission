#!/usr/bin/env bash
# usage: run.sh <worktree> <outfile> <network> <container shell command>
wt=$1; out=$2; net=$3; cmd=$4
docker run --rm --user "$(id -u):$(id -g)" --network "$net" -v "$wt":/w -v rusty-transmission-cargo-registry:/cargo -w /w \
 -e HOME=/tmp -e CARGO_HOME=/cargo -e RUSTUP_HOME=/usr/local/rustup -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 -e TMPDIR=/tmp \
 rusty-transmission/dev:latest sh -c "$cmd" > "$out" 2>&1
echo rc=$? >> "$out"

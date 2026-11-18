D() { n=$1; shift; perl -e 'alarm shift; exec @ARGV or die' 5400 docker run --rm -i --name C37L-gate-$n -v "/Users/amartins/Desktop/1um/rusty-transmission/target/wt/C37":/w -v "/Users/amartins/Desktop/1um/rusty-transmission/upstream":/w/upstream:ro -v rusty-transmission-cargo-registry:/usr/local/cargo/registry -w /w -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 rusty-transmission/dev:latest "$@"; }
L=/Users/amartins/Desktop/1um/rusty-transmission/target/wt/C37/ci-logs
D 1 bash /w/scripts/ci-inner.sh > $L/ci-C37L.log 2>&1; echo $? > $L/ci-C37L.log.rc
D 2 cargo test -p libtransmission --lib c37_signal_order_trace -- --nocapture > $L/trace-C37L.log 2>&1; echo $? > $L/trace-C37L.trace.rc
touch $L/C37L.done

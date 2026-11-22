# usage: ms.sh <label> <seeds a..b> <rate|-> <tests...> ; run twice (SB then TB) inside the container
lab=$1; seeds=$2; rate=$3; shift 3
export MIRI_SYSROOT=/w/target/linux-nightly/miri-sysroot
nat=/w/target/linux-nightly/native
for f in "" "-Zmiri-tree-borrows"; do
  r=""; [ "$rate" != "-" ] && r="-Zmiri-preemption-rate=$rate"
  echo "=== $lab flags [$f] seeds $seeds rate $rate tests: $*"
  MIRIFLAGS="-Zmiri-disable-isolation -Zmiri-native-lib=$nat/libtrnative.so $f -Zmiri-many-seeds=$seeds $r" \
    cargo +"$NIGHTLY" miri test -p libtransmission --lib -- --exact "$@" > /w/scratch/ms-$lab-${f:+tb}${f:-sb}.out 2>&1
  echo "rc=$?"
  grep -E "FAILING SEED" /w/scratch/ms-$lab-${f:+tb}${f:-sb}.out
  grep -m1 -E "Undefined Behavior:" /w/scratch/ms-$lab-${f:+tb}${f:-sb}.out | cut -c1-260
done

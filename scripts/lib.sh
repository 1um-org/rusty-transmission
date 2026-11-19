# Shared helpers for the scripts in this directory. Source it first thing, after `set`:
#   . "$(dirname "${BASH_SOURCE[0]}")/lib.sh"
# Sets `root` (the repository root) and changes into it.
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

# bounded <secs> <cmd> [args...]: run cmd, killed by SIGALRM after <secs> seconds (macOS has no `timeout`)
bounded() { perl -e 'alarm shift; exec @ARGV' "$@"; }

# difftest scripts: the options they share. difftest_opt "$@" sets count, seed or build when "$1" is --count N,
# --seed S or --no-build and puts the number of arguments it used in DT_SHIFT (0 for any other argument).
# The scripts set the defaults of count, seed and build themselves.
difftest_opt() {
  DT_SHIFT=0
  case "$1" in
    --count) count="$2"; DT_SHIFT=2 ;;
    --seed) seed="$2"; DT_SHIFT=2 ;;
    --no-build) build=0; DT_SHIFT=1 ;;
  esac
}

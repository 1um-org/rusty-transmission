# B74 assembly notes
Branch B74 from port (incl. A73), 10 cherry-picks (HK-19 x4, HK-22 x2, HK-24 x1, HK-23 x3), no conflicts. Unit-tip diffs empty; scripts/asan.sh differs from port by HK-19+HK-22 only. Head 4caf89bc.

## B74-R part 1 rebase onto port c561de1e
- DECISIONS.md, commit "B74: records (D-8001..D-8006)...": append conflict at end of file (port added D-7950, D-7991, D-19005; ours D-8001..D-8006). Resolution: kept both, port rows first, ours after.

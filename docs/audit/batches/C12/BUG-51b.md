# BUG-51b (A14-B3..B10) gate follow-up

Fixes
- count-unsafe: SAFETY comment moved directly above `unsafe { &mut *cfg }` (bound to `cfg_ref`) in the 409 retry branch of remote.rs.
- Regression (remote.1617, A14-B5): `availability_pct` saturated the partial sum `desired + sizeWhenDone`, so a huge sizeWhenDone gave 66.6% where C++ (wrapping) gives 83.3%. Now computed exactly in i128. Test `remote::tests::availability_pct_exact_when_partial_sum_exceeds_i64` (before: gr-C12-BUG-51b-before.log FAILED; after: gr-C12-BUG-51b-after.log, utils 9 passed).

Difftest (difftest-lib-C12.log, class UNCLASSIFIED runs=5)
- edge.129 (-t 18 -i), edge.224 (-t abc -i): regression above, fixed.
- edge.218, random.176 (-ne -l), and the fifth run (the same `-ne -l` command on the typical profile): intended, rc 1 instead of 0 with TR_AUTH unset = A14-B8, DEV remote.1620.

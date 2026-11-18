# BUG-33 fixer note (SER-B8, serializer typing), cell B31, part S

## What changed and why
`Field::load` / `Field::save` took an unconstrained `Derived` and cast it to `MemberPtr::Owner` through a raw pointer
(upstream's `static_assert(is_base_of)` was dropped), so a safe `Field::<X>::new(k).load(&mut some_u8, &map)` wrote through a
wrong-typed pointer. Now `load(&self, owner: &mut MemberPtr::Owner, ..)`, `save(&self, owner: &MemberPtr::Owner, ..)` and
`impl<M: Field__MemberPtr, K> Field__Item<M::Owner> for Field<M, K>`. Both `unsafe` casts are gone. The `FieldsTuple` impls are unchanged
(`T` is now forced to equal each field's owner); no caller needed an edit (cargo check clean over the workspace).

## Files
- `crates/libtransmission/src/serializer.rs`: the change, plus the doctests on `Field`. `//|` lines untouched, line-check OK.
- `crates/libtransmission/src/tests/serializer_tests.rs`: not edited (existing field load/save tests cover the round trip).

## Tests
- `serializer::Field` doctests: a `compile_fail` doctest (wrong owner `u8` for an `A`-owned field) and a positive doctest (right owner compiles). Key is `7 as tr_quark`, not `TR_KEY_port`, which overflows the doctest query depth.
- lib `serializer` filter: 17 passed (incl. `SerializerTest_fieldSaveLoad`).

## Evidence (type-level GR)
- `ci-logs/gr-B31-BUG-33-before.log`: base code, `compile_fail` doctest FAILED ("Test compiled successfully, but it's marked `compile_fail`").
- `ci-logs/gr-B31-BUG-33-after.log`: both doctests ok.

## Behaviour changes
None at run time (compile-time typing only). Anchor `[deviation: serializer.020]` at serializer.rs `Field::load`; suggested DEV row `serializer.020` (ids .013/.014 are taken; .015-.019 may be used by other parts, .020 checked free on port/C30*). UPSTREAM_BUGS: no.

## unsafe per file (grep -c unsafe)
serializer.rs: 2 before, 0 after.

## DEFERRED
none.

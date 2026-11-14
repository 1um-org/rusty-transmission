RV1 (apply in review-fix pass):
- tr_popcount: drop DEV tr_popcount.002 (make_unsigned is R4.6 rule-mandated) and its tag; std::popcount via CInt method in scope, drop gap+DEV .001 if possible; rename _marker -> _phantom (R4.8), drop gap tag.
- tr_assert: remove spurious gap tags at lines ~23, ~92.
- tr_arc4: fix UPSTREAM_BUGS UB-tr_arc4-001 translated-as (only key_length==0 panics; OOB key read is unchecked raw read); remove `// [glue]` marker.
- Block-form tags: per-line tags remain valid (COORD decision, v0.3 says block form optional). No change needed.
- `use crate::*;` at line 1: v0.3 rule.
RV2:
- quark: quarks_are_sorted as const fn + const _: () = assert!(...) (R4.20 v0.2); #[must_use] on tr_quark_lookup/get_string_view/new definitions (nodiscard on header decl -> on definition); wrapping_add at quark.rs:~3023; add UB-quark-001 (my_runtime[q - TR_N_KEYS] OOB, panics).
- mime_types: remove `use crate::shim::*;` after <string_view>.
RV4 utils (COORD decisions: [[nodiscard]] -> dropped in v0.3, so #[must_use] findings void; header static inline -> pub is v0.3 rule):
- gap tags for unknown config macros (ENABLE_GETTEXT, __clang_analyzer__, WORKAROUND_CLANG_TIDY_GH44701, __clang__, __has_include) -> now use docs/config-macros.md values; tag only if absent there.
- curl_global_cleanup not run at exit (Global never drops): log DEV utils.0xx (category platform/compile).
- cout/cerr imbue dropped: standard tag or DEV.
- std::from_chars inline parser -> move to shim::from_chars_int (replaced C++ std lib) + DEV replaced-library; shim unit tests.
- tr_strv_to_buf char* buf -> *mut u8.
- wstring_view overload tag reason fix.
- UB-utils-002 cite utils.cc:570 + add anchor above tr_strratio.
- DEV utils.007 reason (bformat!), stale line numbers (informational only; skip).
- anon-namespace items: drop pub (number_range, parseNumberSection, tr_net_init_mgr).
- tr_pathbuf in fmt::arg: verify byte-exact Display.
RV3:
- RULE v0.3: R4.15 std::string_view{ptr,len} / ptr-range assign -> shim::slice_from_raw_parts(ptr,len) (null-safe when len==0); rule-mandated. Apply in bitfield.rs:789 (set_raw) and grep all from_raw_parts in translated code.
- bitfield: remove spurious gap SIZE_MAX; else-line tags harmless (leave); UB-bitfield-001 rust: path update.
- error: DEV error.001 is rule-mandated (remove tag+entry? keep entry but mark "superseded: rule-mandated in v0.3"); c_char path cosmetic.
- bitfield_test: spurious gap stl count; DEV bitfield_test.001 over-logged (rule-mandated §9.2).
- Append-only DEVIATIONS: mark superseded entries with a new line "DEV x withdrawn: rule-mandated (RULEBOOK 0.3)"? -> decide: DEVIATIONS.md is append-only; withdrawals are appended as `WITHDRAWN <id> | reason`.
RV6:
- shim/random.rs: implement libstdc++ 2-division fallback for URBG ranges other than u32/u64 max (u8/u16 tr_rand_int impls); test vs libstdc++ if possible (dev image has g++? reference image does).
- crypto_utils.rs: UB-crypto_utils-001 anchor; DEV .001 text stale (bformat! is rule-mandated -> withdraw), .002/.003 cites fix via WITHDRAWN/CORRECTION lines.
- crypto_utils_openssl.rs: SAFETY notes at :84 :99 must state why; add UB entry for unsynchronised strings_loaded flag (race); DEV openssl .002-.005 category -> compile (correction line); cstr_to_sv lifetime note.
- RULEBOOK §1.3 fallback contradiction (fix in v0.3).
RV5:
- log: apply D-029 to tr_log_level (newtype); tag template head lines (or not needed per v0.2 head-line rule); #[repr(C)] tr_log_state; tr_logGetTimeStr return lifetime: use raw *const [u8] or tie to buf (&'a); time string format: verify vs fmt {:%S} with ms (write a unit test reproducing upstream format "%FT%R:SS.mmm%z"), remove dead Fmt or keep translated; DEV log.003/.004/.006/.008 stale -> CORRECTION lines; tr_logAddMessage reaches file stub -> tr_sys_path_basename must be real before tests log (note).
- tr_strbuf: at/operator_index bound check pos <= size (wrong behaviour); R4.9 v0.2 forms for copy-assign (clone_from), move ctor (new_move), move-assign (operator_move_assign); popdir unsafe -> safe form; NUL write 0.
- values: D-029 newtypes for MemoryUnits, SpeedUnits, Config__Base; NTTP marker-type scheme -> becomes rule in v0.3 (no DEV needed then); stale DEV texts.
- log.rs: tr_log_level still u8 alias (D-029) — apply; adapt serializer Converters for distinct types.
RV10 tests:
- test_fixtures: SessionTest__ZeroTorrentState -> D-029 newtype; note this_ptr aliasing across verify thread (keep, SAFETY note mentions mutex).
- crypto_test: assert! -> debug_assert! (4 sites); WITHDRAWN crypto_test.002, .004 (rule-mandated).
- quark_test: assert! -> debug_assert!, drop gap; WITHDRAWN quark_test.001.
- variant_test: ASSERT_NE(ptr,nullptr) -> ASSERT_TRUE!(opt.is_some()) acceptable (note rule in 1.0: Option null checks).
RV9:
- serializer: Converters__Dispatch for Vec<T> must exclude Vec<u8> (std::string) like is_push_back_range_v; converter_storage -> shim::TypeMap, WITHDRAWN serializer.001; static_assert(is_base_of) dropped but unsafe cast depends -> enforce via trait bound or debug check (or document as compile-time-only invariant upheld by callers + UB entry); variable templates -> assoc const; eprint! -> beprint! (fmt::print), withdraw .002/.003 if rule-mandated; spurious gap detail reopening; ConverterStorage visibility; stale gap texts at ~1789/1804.
- peer_mse: single tag on #if __GNUC__ line; tag `, uint64_t` line; Filter new() holds literal & Default delegates, drop gap; WITHDRAWN peer_mse.005/.006 (rule-mandated Global).
RV7 variant (COORD rulings: #4 returned-pointer Option NOT required — RULEBOOK 1.0 narrows R4.13 to get_if/find_if/value_if accessors; #7 const->mut self casts: record as open item for Phase 4 Miri + rule in 1.0, no change now unless trivial):
- tr_variant__Type -> D-029 newtype; tr_variant_serde__Type -> newtype (assoc consts Benc/Json).
- local std_nullptr_t -> shim::nullptr_t; adapt variant_test/variant_json; WITHDRAWN related DEV entries if now rule-mandated.
- try_emplace: remove mem::forget leak: insert_or_assign does its own find then insert/assign; try_emplace drops its arg normally (WITHDRAWN/CORRECTION variant.001/.002).
- tr_variantMergeDicts params &mut / & (TR_ASSERT compare doesn't count).
- use crate::tr_macros::*; after tr-macros include; drop redundant c_char import; SAFETY one line.
RV8 (COORD rulings: variant_json handler base replaced by shim trait = accepted deviation .001; Map range-for -> glue iter()/iter_mut() on tr_variant__Map (rule 1.0), replace vec_ uses, WITHDRAWN variant_benc.007/variant_json.009):
- benc: Handler -> pub trait Handler (R4.5 interface); remove base field/base()/base_mut(); adapt variant_benc, benc_test (WITHDRAWN benc_test.001 if rule-mandated now); ParserStack__ParentType newtype; protected path/pathStartsWith/pathIs pub(crate); re-export at benc.rs:50 ok-ish (leave).
- variant_benc: write_real overflow -> panic (assert size<=buffer) per §3.1, CORRECTION UB-variant_benc-001 translated-as: panics; write_string/write_int use bwrite! (WITHDRAWN .003/.004); value-less #define tag; using-directive tags; SAFETY notes outside if condition.
- variant_json: shim::nullptr_t; cerrno tag; cosmetic positions ok to leave.
- check tr_variantDictAdd exists.

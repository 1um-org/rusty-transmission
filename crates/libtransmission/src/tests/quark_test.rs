use crate::*;
//@ upstream: tests/libtransmission/quark-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cassert>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/quark.h>
use crate::quark::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using QuarkTest = ::libtransmission::test::TransmissionTest;
pub type QuarkTest = TransmissionTest;
//|
//| TEST_F(QuarkTest, allPredefinedKeysCanBeLookedUp)
//| {
TEST_F!(QuarkTest, allPredefinedKeysCanBeLookedUp, |this| {
//|     for (size_t i = 0; i < TR_N_KEYS; ++i)
//|     {
{ let mut i: usize = 0; while i < TR_N_KEYS as usize {
//|         auto const str = tr_quark_get_string_view(i);
    let str = tr_quark_get_string_view(i);
//|         auto const q = tr_quark_lookup(str);
    let q = tr_quark_lookup(str);
//|         ASSERT_TRUE(q.has_value());
    ASSERT_TRUE!(q.is_some());
//|         assert(q.has_value());
    debug_assert!(q.is_some());
//|         EXPECT_EQ(i, *q);
    EXPECT_EQ!(i, q.unwrap());
//|     }
    i = i.wrapping_add(1); } }
//| }
});
//|
//| TEST_F(QuarkTest, newQuarkByStringView)
//| {
TEST_F!(QuarkTest, newQuarkByStringView, |this| {
//|     auto constexpr UniqueString = std::string_view{ "this string is not a predefined quark" };
    const UniqueString: &[u8] = b"this string is not a predefined quark";
//|     auto const q = tr_quark_new(UniqueString);
    let q = tr_quark_new(UniqueString);
//|     EXPECT_EQ(UniqueString, tr_quark_get_string_view(q));
    EXPECT_EQ!(UniqueString, tr_quark_get_string_view(q));
//| }
});

// BUG-34 regression tests (QUARK-RACE, QUARK-GROWTH, INTERNED-B11, A14-B2 NUL part).

// Number of runtime quarks right now: a fresh probe string gets the next id.
fn bug34_runtime_len() -> usize {
    static PROBE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let n = PROBE.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    tr_quark_new(format!("bug34-probe-{n}").as_bytes()) - (TR_N_KEYS as usize)
}

// QUARK-RACE: eight threads register the same fresh strings; every thread must get one id per string and the
// id must map back to that string.
#[test]
fn bug34_concurrent_new_quark_is_consistent() {
    let strings: Vec<Vec<u8>> = (0..300).map(|i| format!("bug34-race-{i}").into_bytes()).collect();
    let results: Vec<Vec<(usize, tr_quark)>> = std::thread::scope(|s| {
        let handles: Vec<_> = (0..8)
            .map(|t| {
                let strings = &strings;
                s.spawn(move || {
                    let mut out = Vec::new();
                    for k in 0..strings.len() {
                        let i = (k * 7 + t * 13) % strings.len();
                        out.push((i, tr_quark_new(&strings[i])));
                    }
                    out
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut ids: Vec<Option<tr_quark>> = vec![None; strings.len()];
    for r in &results {
        for &(i, q) in r {
            match ids[i] {
                None => ids[i] = Some(q),
                Some(prev) => assert_eq!(prev, q, "two ids for {:?}", String::from_utf8_lossy(&strings[i])),
            }
            assert_eq!(tr_quark_get_string_view(q), &strings[i][..], "id {q} maps to the wrong string");
        }
    }
    let mut all: Vec<tr_quark> = ids.iter().map(|q| q.unwrap()).collect();
    all.sort_unstable();
    all.dedup();
    assert_eq!(all.len(), strings.len(), "ids are not unique");
}

// QUARK-GROWTH: parsing untrusted dicts with unknown keys must not grow the permanent table without bound.
#[test]
fn bug34_parsed_dict_keys_do_not_grow_table_unboundedly() {
    let before = bug34_runtime_len();
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut parsed = 0usize;
    for _ in 0..100_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let key = format!("rnd{x:016x}");
        let text = format!("d{}:{}i1ee", key.len(), key);
        if crate::variant::tr_variant_serde::benc().parse(text.as_bytes()).is_some() {
            parsed += 1;
        }
    }
    let growth = bug34_runtime_len() - before;
    assert!(growth <= 5000, "table grew by {growth} entries ({parsed} parses succeeded)");
    // known keys still parse once the cap is reached
    assert!(crate::variant::tr_variant_serde::benc().parse(b"d4:name3:abce").is_some());
}

// QUARK-GROWTH / A14-B2: a key with an embedded NUL is kept whole and interned once.
#[test]
fn bug34_nul_in_key_is_not_truncated_and_interned_once() {
    let key: &[u8] = b"bug34\0nul\0key";
    let q = tr_quark_new(key);
    assert_eq!(tr_quark_get_string_view(q), key);
    assert_eq!(tr_quark_new(key), q);
    assert_eq!(tr_quark_lookup(key), Some(q));
    assert_ne!(tr_quark_lookup(b"bug34"), Some(q));
    let len = bug34_runtime_len();
    let text: &[u8] = b"d5:bug34i1ee";
    let _ = crate::variant::tr_variant_serde::benc().parse(text);
    let _ = crate::variant::tr_variant_serde::benc().parse(b"d13:bug34\0nul\0keyi1ee");
    let _ = crate::variant::tr_variant_serde::benc().parse(b"d13:bug34\0nul\0keyi1ee");
    // only the probe + the 'bug34' key may have been added
    assert!(bug34_runtime_len() <= len + 3);
}

// INTERNED-B11: every quark string is NUL-terminated (static table and runtime table).
#[test]
fn bug34_interned_c_str_is_nul_terminated() {
    for q in [TR_KEY_peers, TR_KEY_name, TR_KEY_NONE] {
        let s = crate::interned_string::tr_interned_string::new__2(q);
        // SAFETY: c_str() points at len + 1 readable bytes when every quark string is NUL-terminated.
        assert_eq!(unsafe { *s.c_str().add(s.size()) }, 0, "quark {q}");
    }
    let d = crate::interned_string::tr_interned_string::new();
    // SAFETY: the empty value must be a valid empty C string.
    assert_eq!(unsafe { *d.c_str() }, 0);
    let r = crate::interned_string::tr_interned_string::new__3(b"bug34-runtime-str");
    // SAFETY: as above.
    assert_eq!(unsafe { *r.c_str().add(r.size()) }, 0);
}

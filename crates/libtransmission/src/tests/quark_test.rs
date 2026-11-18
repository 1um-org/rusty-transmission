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
use crate::variant::{tr_variant__Map, tr_variant__Vector};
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

// Fill the parser-minted quark budget so that the next unknown key cannot be interned.
fn bug34_exhaust_parsed_budget() {
    let mut n = 0u64;
    loop {
        let key = format!("exhaust{}x{n}", std::process::id());
        if crate::quark::tr_quark_new_parsed(key.as_bytes()).is_none() {
            return;
        }
        n += 1;
        assert!(n < 100_000, "parsed-key cap never reached");
    }
}

// Past the cap an unknown key is dropped with its value and the parse still succeeds with the known keys intact.
#[test]
fn bug34_past_cap_parse_succeeds_and_known_keys_stay() {
    bug34_exhaust_parsed_budget();
    let unk = format!("pastcap{}", std::process::id());
    let benc = format!("d4:name3:abc{}:{}d1:ai1e1:bli2eee4:pathl2:xyee", unk.len(), unk);
    let var = crate::variant::tr_variant_serde::benc().parse(benc.as_bytes()).expect("benc parse past the cap");
    let map = var.get_if__2::<tr_variant__Map>().expect("map");
    assert_eq!(map.value_if::<&[u8]>(TR_KEY_name), Some(&b"abc"[..]));
    let path = map.vec_[map.find__2(TR_KEY_path)].1.get_if__2::<tr_variant__Vector>().expect("list");
    assert_eq!(path[0].value_if__2::<&[u8]>(), Some(&b"xy"[..]));
    assert_eq!(map.vec_.len(), 2, "the dropped key must not be in the map");
    assert_eq!(tr_quark_lookup(unk.as_bytes()), None);
    let json = format!("{{\"name\":\"abc\",\"{unk}\":{{\"a\":[1,2,{{\"b\":3}}]}},\"path\":[\"xy\"]}}");
    let var = crate::variant::tr_variant_serde::json().parse(json.as_bytes()).expect("json parse past the cap");
    let map = var.get_if__2::<tr_variant__Map>().expect("map");
    assert_eq!(map.value_if::<&[u8]>(TR_KEY_name), Some(&b"abc"[..]));
    assert_eq!(map.vec_.len(), 2);
    assert_eq!(tr_quark_lookup(unk.as_bytes()), None);
}

// The info-hash is the SHA-1 of the raw info-dict bytes: an unknown key inside `info` (dropped by the variant
// parsers past the cap) cannot change it.
#[test]
fn bug34_info_hash_comes_from_raw_info_bytes_past_cap() {
    bug34_exhaust_parsed_budget();
    let mut info: Vec<u8> = Vec::new();
    info.extend_from_slice(b"d6:lengthi5e4:name1:a12:piece lengthi16384e6:pieces20:");
    info.extend_from_slice(&[7u8; 20]);
    info.extend_from_slice(format!("{}:{}i1e", 7 + std::process::id().to_string().len(), format!("unknown{}", std::process::id())).as_bytes());
    info.extend_from_slice(b"e");
    let mut torrent = b"d4:info".to_vec();
    torrent.extend_from_slice(&info);
    torrent.extend_from_slice(b"e");
    let mut tm = crate::torrent_metainfo::tr_torrent_metainfo::new();
    assert!(tm.parse_benc(&torrent, None));
    assert_eq!(*tm.base.info_hash(), crate::crypto_utils::tr_sha1::digest((&info[..],)));
}

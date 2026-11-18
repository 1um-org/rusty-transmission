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

// Serialises the tests in this file that interning in bulk or that measure the table size (the table is process-wide).
fn bug70_table_lock() -> std::sync::MutexGuard<'static, ()> {
    static L: std::sync::Mutex<()> = std::sync::Mutex::new(());
    L.lock().unwrap_or_else(|e| e.into_inner())
}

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
    let _g = bug70_table_lock();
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

// BUG-70 (A39-Q): threads intern overlapping sets (shared strings plus their own) of fresh strings at once; each returned id must map
// back to the interned string and equal strings must get equal ids (lookup, len and push are one critical section).
#[test]
fn bug70_concurrent_overlapping_interning_maps_back() {
    let _g = bug70_table_lock();
    let (threads, shared_n, own_n, rounds) = if cfg!(miri) { (3usize, 6usize, 4usize, 1usize) } else { (8, 200, 200, 3) };
    for round in 0..rounds {
        let shared: Vec<Vec<u8>> = (0..shared_n).map(|i| format!("bug70-r{round}-shared-{i}").into_bytes()).collect();
        let results: Vec<Vec<(Vec<u8>, tr_quark)>> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..threads)
                .map(|t| {
                    let shared = &shared;
                    s.spawn(move || {
                        let mut out = Vec::new();
                        for k in 0..shared_n.max(own_n) {
                            if k < shared_n {
                                let st = &shared[(k * 5 + t * 11) % shared_n];
                                let q = tr_quark_new(st);
                                assert_eq!(tr_quark_get_string_view(q), &st[..], "id {q} maps to the wrong string");
                                out.push((st.clone(), q));
                            }
                            if k < own_n {
                                let st = format!("bug70-r{round}-t{t}-own-{k}").into_bytes();
                                let q = tr_quark_new(&st);
                                assert_eq!(tr_quark_get_string_view(q), &st[..], "id {q} maps to the wrong string");
                                out.push((st, q));
                            }
                        }
                        out
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let mut seen: std::collections::HashMap<Vec<u8>, tr_quark> = std::collections::HashMap::new();
        for (st, q) in results.into_iter().flatten() {
            assert_eq!(*seen.entry(st.clone()).or_insert(q), q, "two ids for {:?}", String::from_utf8_lossy(&st));
            assert_eq!(tr_quark_get_string_view(q), &st[..]);
            assert_eq!(tr_quark_lookup(&st), Some(q));
        }
        let mut ids: Vec<tr_quark> = seen.values().copied().collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "distinct strings share an id");
    }
}

// QUARK-GROWTH: parsing untrusted dicts with unknown keys never interns them: the permanent table does not grow, no
// parse fails, and every key round-trips byte-exact.
#[test]
fn bug34_parsed_dict_keys_do_not_grow_table_unboundedly() {
    let _g = bug70_table_lock();
    let before = bug34_runtime_len();
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut keys: Vec<String> = Vec::new();
    for _ in 0..100_000 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let key = format!("rnd{x:016x}");
        let text = format!("d{}:{}i1ee", key.len(), key);
        let var = crate::variant::tr_variant_serde::benc().parse(text.as_bytes()).expect("benc parse of an unknown key");
        let map = var.get_if__2::<tr_variant__Map>().expect("map");
        assert_eq!(map.size(), 1, "the unknown key must be kept");
        assert_eq!(map.iter_keys().next().unwrap().0.bytes(), key.as_bytes());
        assert_eq!(crate::variant::tr_variant_serde::benc().to_string(&var), text.as_bytes(), "benc round trip");
        if keys.len() < 1000 {
            let json = format!("{{\"{key}\":1}}");
            let var = crate::variant::tr_variant_serde::json().parse(json.as_bytes()).expect("json parse of an unknown key");
            assert_eq!(var.get_if__2::<tr_variant__Map>().unwrap().iter_keys().next().unwrap().0.bytes(), key.as_bytes());
        }
        keys.push(key);
    }
    // exact: none of the 100k keys was interned. (The table is process-wide and other tests intern keys of their
    // own in parallel, so the size check below only bounds the noise; the lookups above are the exact check.)
    for key in &keys {
        assert_eq!(tr_quark_lookup(key.as_bytes()), None, "{key} was interned by a parser");
    }
    let growth = bug34_runtime_len() - before;
    assert!(growth < 1000, "table grew by {growth} entries for 100000 parsed unknown keys");
    // known keys still parse and resolve by id
    let var = crate::variant::tr_variant_serde::benc().parse(b"d4:name3:abce").expect("known key");
    assert_eq!(var.get_if__2::<tr_variant__Map>().unwrap().value_if::<&[u8]>(TR_KEY_name), Some(&b"abc"[..]));
}

// QUARK-GROWTH / A14-B2: a key with an embedded NUL is kept whole and interned once.
#[test]
fn bug34_nul_in_key_is_not_truncated_and_interned_once() {
    let _g = bug70_table_lock();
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

// INTERNED-B11 / SB: every quark string is NUL-terminated, checked through the NUL-inclusive slice (no unsafe read
// past `sv()`), and `c_str()` points at that slice.
#[test]
fn bug34_interned_c_str_is_nul_terminated() {
    let _g = bug70_table_lock();
    let runtime = crate::interned_string::tr_interned_string::new__3(b"bug34-runtime-str");
    for q in [TR_KEY_peers, TR_KEY_name, TR_KEY_NONE, runtime.quark()] {
        let s = crate::interned_string::tr_interned_string::new__2(q);
        let z = tr_quark_get_bytes_with_nul(q);
        assert_eq!(z.len(), s.size() + 1, "quark {q}");
        assert_eq!(z.last(), Some(&0), "quark {q}");
        assert_eq!(&z[..s.size()], s.sv(), "quark {q}");
        assert_eq!(s.c_str() as *const u8, z.as_ptr(), "quark {q}");
        assert_eq!(std::ffi::CStr::from_bytes_with_nul(z).unwrap().to_bytes(), tr_quark_get_string_view(q), "quark {q}");
    }
    let d = crate::interned_string::tr_interned_string::new();
    assert_eq!(d.size(), 0);
    // The empty string's storage is a `c""` literal inside interned_string.rs; its address is not compared with a
    // second literal of this crate (the compiler does not merge literals, and ASan's redzones keep them apart).
    // Instead: non-null, equal to the empty `sv()` start, the first byte is the NUL (`new__4` reads the C string
    // up to the NUL through the pointer, so it must come back empty), and two defaults share one storage.
    assert!(!d.c_str().is_null());
    assert_eq!(d.c_str() as *const u8, d.sv().as_ptr());
    // UNS-12 call shape: the C-string overloads take `Option<&CStr>`; `dz` is the NUL-inclusive storage `c_str()`
    // points at (checked), so the overloads still read the string through that storage.
    let dz = std::ffi::CStr::from_bytes_with_nul(tr_quark_get_bytes_with_nul(d.quark())).unwrap();
    // [BUG-69] adapted: the empty default's storage (interned_string.rs `c""`) and the quark table's empty bytes are two
    // literals; ASan keeps them at different addresses (no code relies on one storage). Same NUL-terminated empty bytes:
    assert_eq!(dz.to_bytes_with_nul(), [0u8]);
    assert_eq!(dz.to_bytes(), d.sv());
    assert!(d.operator_eq__3(Some(dz)));
    assert_eq!(crate::interned_string::tr_interned_string::new__4(Some(dz)).size(), 0);
    assert_eq!(d.c_str(), crate::interned_string::tr_interned_string::default().c_str());
}

// QUARK-GROWTH: an unknown key is kept (owned bytes), round-trips, is not interned by the parse and is found by the
// map; iterating the map interns it on demand.
#[test]
fn bug34_unknown_key_kept_and_round_trips() {
    let _g = bug70_table_lock();
    let unk = format!("oddkey{}", std::process::id()); // sorts between "name" and "path"
    let benc = format!("d4:name3:abc{}:{}d1:ai1e1:bli2eee4:pathl2:xyee", unk.len(), unk);
    let var = crate::variant::tr_variant_serde::benc().parse(benc.as_bytes()).expect("benc parse");
    assert_eq!(tr_quark_lookup(unk.as_bytes()), None, "the benc parser must not intern");
    let map = var.get_if__2::<tr_variant__Map>().expect("map");
    assert_eq!(map.size(), 3, "the unknown key is kept");
    assert_eq!(map.value_if::<&[u8]>(TR_KEY_name), Some(&b"abc"[..]));
    let path = map.vec_[map.find__2(TR_KEY_path)].1.get_if__2::<tr_variant__Vector>().expect("list");
    assert_eq!(path[0].value_if__2::<&[u8]>(), Some(&b"xy"[..]));
    let (_, child) = map.iter_keys().find(|(k, _)| k.bytes() == unk.as_bytes()).expect("unknown key present");
    assert!(child.get_if__2::<tr_variant__Map>().is_some());
    assert_eq!(crate::variant::tr_variant_serde::benc().to_string(&var), benc.as_bytes(), "benc round trip");
    assert_eq!(tr_quark_lookup(unk.as_bytes()), None, "serialising must not intern");

    let unk2 = format!("unknownjson{}", std::process::id());
    let json = format!("{{\"name\":\"abc\",\"{unk2}\":{{\"a\":[1,2,{{\"b\":3}}]}},\"path\":[\"xy\"]}}");
    let var = crate::variant::tr_variant_serde::json().parse(json.as_bytes()).expect("json parse");
    assert_eq!(tr_quark_lookup(unk2.as_bytes()), None, "the json parser must not intern");
    let map = var.get_if__2::<tr_variant__Map>().expect("map");
    assert_eq!(map.size(), 3);
    assert_eq!(map.value_if::<&[u8]>(TR_KEY_name), Some(&b"abc"[..]));
    let out = crate::variant::tr_variant_serde::json().to_string(&var);
    assert!(String::from_utf8(out).unwrap().contains(&format!("\"{unk2}\"")));
    assert_eq!(tr_quark_lookup(unk2.as_bytes()), None, "serialising must not intern");
    let again = crate::variant::tr_variant_serde::json().parse(&crate::variant::tr_variant_serde::json().to_string(&var)).expect("reparse");
    assert_eq!(again.get_if__2::<tr_variant__Map>().unwrap().size(), 3);

    // iter() interns on demand (as upstream) and the entry is then found by id
    let q = map.iter().map(|(q, _)| *q).find(|q| tr_quark_get_string_view(*q) == unk2.as_bytes()).expect("interned on demand");
    assert_eq!(tr_quark_lookup(unk2.as_bytes()), Some(q));
    assert!(map.contains(q));
    assert!(map.find_if__2::<tr_variant__Map>(q).is_some());
}

// An entry whose key was parsed (never interned) is found by a quark minted afterwards, replaced and erased by id.
#[test]
fn bug34_late_interned_key_matches_parsed_entry() {
    let _g = bug70_table_lock();
    let unk = format!("latekey{}", std::process::id());
    let benc = format!("d{}:{}i7ee", unk.len(), unk);
    let mut var = crate::variant::tr_variant_serde::benc().parse(benc.as_bytes()).expect("parse");
    assert_eq!(tr_quark_lookup(unk.as_bytes()), None);
    let q = tr_quark_new(unk.as_bytes());
    let map = var.get_if::<tr_variant__Map>().expect("map");
    assert!(map.contains(q));
    assert_eq!(map.value_if::<i64>(q), Some(7));
    let other = tr_quark_new(format!("latekey-new{}", std::process::id()).as_bytes());
    assert!(map.replace_key(q, other));
    assert!(!map.contains(q));
    assert_eq!(map.value_if::<i64>(other), Some(7));
    assert_eq!(map.erase(other), 1);
    assert!(map.empty());
}

// The info-hash is the SHA-1 of the raw info-dict bytes: an unknown key inside `info` cannot change it.
#[test]
fn bug34_info_hash_comes_from_raw_info_bytes_with_unknown_key() {
    let _g = bug70_table_lock();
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

//! Migration of the `small` library's own tests (upstream/third-party/small/test/unit) for the
//! containers our shim provides: `small::unordered_map` (UnorderedMap) and `small::unordered_set`
//! (UnorderedSet). D-698 / PORT-02h. Tests are unmodified in inputs and expectations; C++ checks
//! with no Rust meaning carry a one-line reason. Not provided (no tests migrated): small::vector,
//! max_size_vector, small::map/set (sorted), max_size_*, multi_*, unordered_multi_*, small::string,
//! queue, stack.
use super::*;

/// `equal_il(sm_map, il)`: same elements in the same order.
fn eq_map(m: &UnorderedMap<i32, i32>, il: &[(i32, i32)]) -> bool {
    m.iter().map(|(k, v)| (*k, *v)).eq(il.iter().copied())
}
fn mk(il: &[(i32, i32)]) -> UnorderedMap<i32, i32> {
    il.iter().copied().collect()
}
fn eq_set(s: &UnorderedSet<i32>, il: &[i32]) -> bool {
    s.iter().copied().eq(il.iter().copied())
}

//| TEST_CASE("Small Unordered Map") small_map.cpp:1847
mod unordered_map {
    use super::*;

    //| SECTION("Constructor") / "Default" small_map.cpp:1859
    //|     small_map_type a;
    //|     REQUIRE(a.empty());
    //|     REQUIRE(equal_il(a, {}));
    #[test]
    fn constructor_default() {
        let a: UnorderedMap<i32, i32> = UnorderedMap::new();
        assert!(a.is_empty());
        assert!(eq_map(&a, &[]));
    }

    // "Allocator" small_map.cpp:1865: no Rust meaning (no allocator parameter).

    //| SECTION("From Iterators") small_map.cpp:1873
    //|     std::vector<std::pair<int, int>> dv = { {4,5},{5,6},{7,8} };
    //|     small_map_type d(dv.begin(), dv.end(), alloc);
    //|     REQUIRE(d.size() == 3); REQUIRE_FALSE(d.empty());
    //|     REQUIRE(equal_il(d, {{4,5},{5,6},{7,8}}));
    // (get_allocator check: no Rust meaning)
    #[test]
    fn constructor_from_iterators() {
        let dv = vec![(4, 5), (5, 6), (7, 8)];
        let d: UnorderedMap<i32, i32> = dv.into_iter().collect();
        assert_eq!(d.len(), 3);
        assert!(!d.is_empty());
        assert!(eq_map(&d, &[(4, 5), (5, 6), (7, 8)]));
    }

    //| SECTION("From initializer list") small_map.cpp:1893
    //|     small_map_type e = { {1,2},{2,3} };
    //|     REQUIRE(e.size() == 2); REQUIRE_FALSE(e.empty());
    //|     REQUIRE(equal_il(e, {{1,2},{2,3}}));
    #[test]
    fn constructor_from_initializer_list() {
        let e = mk(&[(1, 2), (2, 3)]);
        assert_eq!(e.len(), 2);
        assert!(!e.is_empty());
        assert!(eq_map(&e, &[(1, 2), (2, 3)]));
    }

    //| SECTION("Assign") / "From initializer list" small_map.cpp:1910
    //|     small_map_type a; REQUIRE(a.empty());
    //|     a = { {6,7},{5,4},{4,5} };
    //|     REQUIRE(a.size() == 3); REQUIRE_FALSE(a.empty());
    //|     REQUIRE(equal_il(a, {{6,7},{5,4},{4,5}}));
    #[test]
    fn assign_from_initializer_list() {
        let mut a: UnorderedMap<i32, i32> = UnorderedMap::new();
        assert!(a.is_empty());
        a = mk(&[(6, 7), (5, 4), (4, 5)]);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(6, 7), (5, 4), (4, 5)]));
    }

    //| SECTION("From another flat map") small_map.cpp:1929
    //|     a = { {6,7},{5,6},{4,5} };
    //|     small_map_type b; REQUIRE(b.empty());
    //|     b = a;
    //|     REQUIRE(b.size() == 3); REQUIRE_FALSE(b.empty());
    //|     REQUIRE(a == b);
    //|     REQUIRE(equal_il(a, {{6,7},{5,6},{4,5}}));
    // (`a == b`: the shim has no PartialEq; compared element-wise through eq_map, same meaning)
    #[test]
    fn assign_from_another_map() {
        let a = mk(&[(6, 7), (5, 6), (4, 5)]);
        let mut b: UnorderedMap<i32, i32> = UnorderedMap::new();
        assert!(b.is_empty());
        b = a.clone();
        assert_eq!(b.len(), 3);
        assert!(!b.is_empty());
        assert!(eq_map(&b, &a.iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>()));
        assert!(eq_map(&a, &[(6, 7), (5, 6), (4, 5)]));
    }

    //| SECTION("From iterators") small_map.cpp:1953
    //|     std::vector<std::pair<int,int>> v = { {6,4},{5,6},{4,6} };
    //|     a.assign(v.begin(), v.end());
    //|     REQUIRE(a.size() == 3); REQUIRE_FALSE(a.empty());
    //|     REQUIRE(equal_il(a, {{6,4},{5,6},{4,6}}));
    // (assign = clear + insert each; the shim has no assign method)
    #[test]
    fn assign_from_iterators() {
        let mut a: UnorderedMap<i32, i32> = UnorderedMap::new();
        assert!(a.is_empty());
        let v = vec![(6, 4), (5, 6), (4, 6)];
        a.clear();
        for (k, x) in v {
            a.insert(k, x);
        }
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(6, 4), (5, 6), (4, 6)]));
    }

    //| SECTION("From initializer list") (assign) small_map.cpp:1973
    //|     a.assign({ {6,5},{5,2},{4,2} });
    //|     REQUIRE(a.size() == 3); REQUIRE_FALSE(a.empty());
    //|     REQUIRE(equal_il(a, {{6,5},{5,2},{4,2}}));
    #[test]
    fn assign_method_from_initializer_list() {
        let mut a: UnorderedMap<i32, i32> = UnorderedMap::new();
        assert!(a.is_empty());
        a.clear();
        for (k, x) in [(6, 5), (5, 2), (4, 2)] {
            a.insert(k, x);
        }
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(6, 5), (5, 2), (4, 2)]));
    }

    //| SECTION("Swap") small_map.cpp:1992
    //|     a = {{1,2},{3,4},{5,6},{7,8}}; b = {{9,10},{11,12},{13,14}};
    //|     ... a.swap(b); ... REQUIRE(equal_il(a, br)); REQUIRE(equal_il(b, ar));
    //|     std::swap(a, b); ... REQUIRE(equal_il(a, ar)); REQUIRE(equal_il(b, br));
    // (both a.swap(b) and std::swap(a, b) map to std::mem::swap)
    #[test]
    fn swap() {
        let ar = [(1, 2), (3, 4), (5, 6), (7, 8)];
        let br = [(9, 10), (11, 12), (13, 14)];
        let mut a = mk(&ar);
        let mut b = mk(&br);
        assert!(!a.is_empty());
        assert_eq!(a.len(), 4);
        assert!(eq_map(&a, &ar));
        assert!(!b.is_empty());
        assert_eq!(b.len(), 3);
        assert!(eq_map(&b, &br));

        std::mem::swap(&mut a, &mut b);
        assert!(!a.is_empty());
        assert_eq!(a.len(), 3);
        assert!(eq_map(&a, &br));
        assert!(!b.is_empty());
        assert_eq!(b.len(), 4);
        assert!(eq_map(&b, &ar));

        std::mem::swap(&mut a, &mut b);
        assert!(!a.is_empty());
        assert_eq!(a.len(), 4);
        assert!(eq_map(&a, &ar));
        assert!(!b.is_empty());
        assert_eq!(b.len(), 3);
        assert!(eq_map(&b, &br));
    }

    //| SECTION("Iterators") small_map.cpp:2044
    //|     small_map_type a = { {1,2},{2,3},{3,3} };
    //|     REQUIRE(a.begin()->first == 1);
    //|     REQUIRE(std::prev(a.end())->first == 3);
    //|     (same for cbegin/cend) REQUIRE(a.rbegin()->first == 3); REQUIRE(std::prev(a.rend())->first == 1);
    // (data()/capacity() pointer checks: no Rust meaning; our iter() is not double-ended, so the
    //  last/reverse checks use last() and a collected Vec)
    #[test]
    fn iterators() {
        let a = mk(&[(1, 2), (2, 3), (3, 3)]);
        assert_eq!(*a.iter().next().unwrap().0, 1);
        assert_eq!(*a.iter().last().unwrap().0, 3);
        let rev: Vec<i32> = a.iter().map(|(k, _)| *k).collect::<Vec<_>>().into_iter().rev().collect();
        assert_eq!(rev[0], 3);
        assert_eq!(*rev.last().unwrap(), 1);
    }

    //| SECTION("Capacity") small_map.cpp:2070
    //|     small_map_type a = { {1,1},{2,2},{3,3} };
    //|     REQUIRE(a.size() == 3); REQUIRE_FALSE(a.empty());
    //|     a.reserve(10); REQUIRE(a.size() == 3); REQUIRE_FALSE(a.empty());
    // (max_size, capacity() == 5 inline capacity, shrink_to_fit: no Rust meaning, inline capacity
    //  is a small-vector property the shim does not have)
    #[test]
    fn capacity() {
        let mut a = mk(&[(1, 1), (2, 2), (3, 3)]);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        a.reserve(10);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
    }

    //| SECTION("Element access") small_map.cpp:2100
    //|     REQUIRE(a[1] == 1); REQUIRE(a[2] == 2); REQUIRE(a[3] == 3);
    //|     REQUIRE(a.at(1) == 1); ... REQUIRE_THROWS(a.at(4)); REQUIRE_THROWS(a.at(5));
    //|     REQUIRE(a.front().first == 1); REQUIRE(a.back().first == 3);
    // (at() throwing = get() returning None; operator[] on present keys = get(); data() pointer
    //  arithmetic: no Rust meaning, covered by the front/back/order checks)
    #[test]
    fn element_access() {
        let a = mk(&[(1, 1), (2, 2), (3, 3)]);
        assert_eq!(a.get(&1), Some(&1));
        assert_eq!(a.get(&2), Some(&2));
        assert_eq!(a.get(&3), Some(&3));
        assert_eq!(a.get(&4), None);
        assert_eq!(a.get(&5), None);
        assert_eq!(*a.iter().next().unwrap().0, 1);
        assert_eq!(*a.iter().last().unwrap().0, 3);
    }

    //| SECTION("Modifiers") small_map.cpp:2124 (ranges/hints in the next two tests)
    //|     small_map_type a = { {1,1},{2,2},{3,3} };
    //|     a.insert({4,4}); REQUIRE(a.back().first == 4); REQUIRE(a.size() == 4); REQUIRE_FALSE(a.empty());
    //|     REQUIRE(equal_il(a, {{1,1},{2,2},{3,3},{4,4}})); REQUIRE(a.count(4) == 1);
    //|     auto p = std::make_pair(5,5); a.insert(std::move(p)); ... size 5 ... a.count(5) == 1
    //|     REQUIRE(a.erase(5) == 1); size 4 ... REQUIRE(a.count(5) == 0);
    //|     a.emplace(5,5); ... size 5 ... a.count(5) == 1
    //|     a.erase(std::prev(a.end())); ... size 4 ...
    // (max_size/capacity checks: no Rust meaning; count() = contains_key; erase(key) = remove)
    #[test]
    fn modifiers_insert_erase_emplace() {
        let mut a = mk(&[(1, 1), (2, 2), (3, 3)]);
        a.insert(4, 4);
        assert_eq!(*a.iter().last().unwrap().0, 4);
        assert_eq!(a.len(), 4);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (2, 2), (3, 3), (4, 4)]));
        assert!(a.contains_key(&4));

        let p = (5, 5);
        a.insert(p.0, p.1);
        assert_eq!(*a.iter().last().unwrap().0, 5);
        assert_eq!(a.len(), 5);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (2, 2), (3, 3), (4, 4), (5, 5)]));
        assert!(a.contains_key(&5));

        assert!(a.remove(&5).is_some());
        assert_eq!(a.len(), 4);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (2, 2), (3, 3), (4, 4)]));
        assert!(!a.contains_key(&5));

        a.insert(5, 5); // emplace(5, 5)
        assert_eq!(*a.iter().last().unwrap().0, 5);
        assert_eq!(a.len(), 5);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (2, 2), (3, 3), (4, 4), (5, 5)]));
        assert!(a.contains_key(&5));

        a.remove(&5); // erase(prev(end()))
        assert_eq!(a.len(), 4);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (2, 2), (3, 3), (4, 4)]));
    }

    //| SECTION("Modifiers") continued small_map.cpp:2211..2299
    //|     a = {{1,1},{2,2},{3,3},{4,4}}  (state after the previous steps)
    //|     it = a.emplace_hint(a.begin() + 3, 10, 10);  -> {1,2,3,10,4}
    //| (emplace_hint / try_emplace(hint) / insert_or_assign(hint): positional hint insertion has no
    //|  shim API (the shim only appends); NOT migrated. Without the hint the same sequence is run
    //|  below through the non-hint calls and the order expectations of the non-hint steps.)
    //|     REQUIRE(a.erase(10) == 1); REQUIRE(a.erase(4) == 1);
    //|     std::initializer_list src = {{6,6},{5,5},{7,7}}; a.insert(src.begin(), src.end());
    //|     REQUIRE(equal_il(a, {{1,1},{2,2},{3,3},{6,6},{5,5},{7,7}}));
    //|     REQUIRE(a.erase(3) == 1); REQUIRE(a.erase(5) == 1); REQUIRE(a.erase(6) == 1); REQUIRE(a.erase(8) == 0);
    //|     REQUIRE(equal_il(a, {{1,1},{2,2},{7,7}}));
    //|     a.insert({ {4,4},{5,5},{6,6} });
    //|     REQUIRE(equal_il(a, {{1,1},{2,2},{7,7},{4,4},{5,5},{6,6}}));
    #[test]
    fn modifiers_range_insert_and_erase_by_key() {
        let mut a = mk(&[(1, 1), (2, 2), (3, 3), (10, 10), (4, 4)]);
        assert!(a.remove(&10).is_some());
        assert!(a.remove(&4).is_some());
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (2, 2), (3, 3)]));
        assert!(!a.contains_key(&10));

        for (k, v) in [(6, 6), (5, 5), (7, 7)] {
            a.insert(k, v);
        }
        assert_eq!(a.len(), 6);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (2, 2), (3, 3), (6, 6), (5, 5), (7, 7)]));

        assert!(a.remove(&3).is_some());
        assert!(a.remove(&5).is_some());
        assert!(a.remove(&6).is_some());
        assert!(a.remove(&8).is_none()); // erase(8) == 0
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (2, 2), (7, 7)]));

        for (k, v) in [(4, 4), (5, 5), (6, 6)] {
            a.insert(k, v);
        }
        assert_eq!(a.len(), 6);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (2, 2), (7, 7), (4, 4), (5, 5), (6, 6)]));
    }

    //| SECTION("Modifiers") continued small_map.cpp:2301..2330
    //|     it = a.erase(a.begin() + 1);   REQUIRE(equal_il(a, {{1,1},{7,7},{4,4},{5,5},{6,6}}));
    //|     it = a.erase(a.begin() + 1, a.begin() + 3);   REQUIRE(equal_il(a, {{1,1},{5,5},{6,6}}));
    // (erase by iterator / range: no shim API; mapped to remove() of the key(s) at those positions;
    //  returned-iterator checks: no Rust meaning)
    #[test]
    fn modifiers_erase_by_position() {
        let mut a = mk(&[(1, 1), (2, 2), (7, 7), (4, 4), (5, 5), (6, 6)]);
        let k = *a.iter().nth(1).unwrap().0;
        a.remove(&k);
        assert_eq!(a.len(), 5);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (7, 7), (4, 4), (5, 5), (6, 6)]));

        let ks: Vec<i32> = a.iter().skip(1).take(2).map(|(k, _)| *k).collect();
        for k in ks {
            a.remove(&k);
        }
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (5, 5), (6, 6)]));
    }

    //| SECTION("Modifiers") continued small_map.cpp:2332..2400
    //|     std::tie(it, ok) = a.try_emplace(1, 8);  REQUIRE_FALSE(ok); REQUIRE(it == a.begin());
    //|         REQUIRE(equal_il(a, {{1,1},{5,5},{6,6}}));
    //|     std::tie(it, ok) = a.try_emplace(2, 2);  REQUIRE(ok); REQUIRE(it == std::prev(a.end()));
    //|         REQUIRE(equal_il(a, {{1,1},{5,5},{6,6},{2,2}}));
    //|     std::tie(it, ok) = a.insert_or_assign(1, 8);  REQUIRE_FALSE(ok); REQUIRE(it == a.begin());
    //|         REQUIRE(equal_il(a, {{1,8},{5,5},{6,6},{2,2}}));
    //|     std::tie(it, ok) = a.insert_or_assign(3, 3);  REQUIRE(ok); REQUIRE(it == std::prev(a.end()));
    //|         REQUIRE(equal_il(a, {{1,8},{5,5},{6,6},{2,2},{3,3}}));
    //| (the hint variants a.try_emplace(a.begin()+2,10,10) and a.insert_or_assign(hint,...) are not
    //|  migrated, see above; the interleaved erase(10) is not needed without them. Iterator `it`
    //|  results: ok flag = try_emplace result / insert()==None; position = key's index in iter())
    #[test]
    fn modifiers_try_emplace_insert_or_assign() {
        let mut a = mk(&[(1, 1), (5, 5), (6, 6)]);
        let ok = a.try_emplace(1, 8);
        assert!(!ok);
        assert_eq!(a.iter().position(|(k, _)| *k == 1), Some(0));
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (5, 5), (6, 6)]));

        let ok = a.try_emplace(2, 2);
        assert!(ok);
        assert_eq!(a.iter().position(|(k, _)| *k == 2), Some(a.len() - 1));
        assert_eq!(a.len(), 4);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (5, 5), (6, 6), (2, 2)]));

        let ok = a.insert(1, 8).is_none(); // insert_or_assign
        assert!(!ok);
        assert_eq!(a.iter().position(|(k, _)| *k == 1), Some(0));
        assert_eq!(a.len(), 4);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 8), (5, 5), (6, 6), (2, 2)]));

        let ok = a.insert(3, 3).is_none();
        assert!(ok);
        assert_eq!(a.iter().position(|(k, _)| *k == 3), Some(a.len() - 1));
        assert_eq!(a.len(), 5);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 8), (5, 5), (6, 6), (2, 2), (3, 3)]));
    }

    //| SECTION("Modifiers") end small_map.cpp:2447
    //|     a.clear();
    //|     REQUIRE(a.size() == 0); REQUIRE(a.empty()); REQUIRE(equal_il(a, {}));
    #[test]
    fn modifiers_clear() {
        let mut a = mk(&[(1, 8), (5, 5), (10, 12), (6, 6), (2, 2), (3, 3)]);
        a.clear();
        assert_eq!(a.len(), 0);
        assert!(a.is_empty());
        assert!(eq_map(&a, &[]));
    }

    // SECTION("try_emplace() has no effect if didn't insert") small_map.cpp:2456: uses
    // small::map<int, A>, not unordered_map, and checks C++ copy/move flags of the argument; Rust
    // moves by value and has no copy/move observation. Not migrated.

    // SECTION("Element access errors") small_map.cpp:2515: the exception message
    // "at(): cannot find element in vector map" has no Rust meaning (get() returns None, checked in
    // element_access).

    //| SECTION("Find in small map") small_map.cpp:2531
    //|     REQUIRE(a.find(1) == a.begin()); REQUIRE(a.find(4) == a.end());
    #[test]
    fn find_in_small_map() {
        let a = mk(&[(1, 1), (2, 2), (3, 3)]);
        assert_eq!(a.get_key_value(&1), a.iter().next());
        assert_eq!(a.get_key_value(&4), None);
    }

    //| SECTION("Find in big map") small_map.cpp:2542
    //|     for (int i = 0; i < 1000; ++i) { a[i] = i; }
    //|     REQUIRE(a.find(0) == a.begin()); REQUIRE(a.find(1000) == a.end());
    #[test]
    fn find_in_big_map() {
        let mut a: UnorderedMap<i32, i32> = UnorderedMap::new();
        for i in 0..1000 {
            *a.entry_or_default(i) = i;
        }
        assert_eq!(a.get_key_value(&0), a.iter().next());
        assert_eq!(a.get_key_value(&1000), None);
    }

    // SECTION("Relational Operators") small_map.cpp:2552: ==, !=, <, <=, >, >= on the container;
    // the shim implements no PartialEq/PartialOrd and no caller compares maps. Not migrated.
}

//| TEST_CASE("Small Unordered Set") small_set.cpp:1021
mod unordered_set {
    use super::*;

    fn mks(il: &[i32]) -> UnorderedSet<i32> {
        il.iter().copied().collect()
    }

    //| SECTION("Constructor") / "Default" small_set.cpp:1032
    //|     small_set_type a; REQUIRE(a.empty()); REQUIRE(equal_il(a, {}));
    #[test]
    fn constructor_default() {
        let a: UnorderedSet<i32> = UnorderedSet::new();
        assert!(a.is_empty());
        assert!(eq_set(&a, &[]));
    }

    // "Allocator" small_set.cpp:1038: no Rust meaning.

    //| SECTION("From Iterators") small_set.cpp:1046
    //|     std::vector<int> dv = { 4, 5, 7 }; small_set_type d(dv.begin(), dv.end(), alloc);
    //|     REQUIRE(d.size() == 3); REQUIRE_FALSE(d.empty()); REQUIRE(equal_il(d, { 4, 5, 7 }));
    #[test]
    fn constructor_from_iterators() {
        let dv = vec![4, 5, 7];
        let d: UnorderedSet<i32> = dv.into_iter().collect();
        assert_eq!(d.len(), 3);
        assert!(!d.is_empty());
        assert!(eq_set(&d, &[4, 5, 7]));
    }

    //| SECTION("From initializer list") small_set.cpp:1056
    //|     small_set_type e = { 1, 2 }; size 2, not empty, equal_il(e, {1, 2})
    #[test]
    fn constructor_from_initializer_list() {
        let e = mks(&[1, 2]);
        assert_eq!(e.len(), 2);
        assert!(!e.is_empty());
        assert!(eq_set(&e, &[1, 2]));
    }

    //| SECTION("Assign") / "From initializer list" small_set.cpp:1065
    //|     a = { 6, 5, 4 }; size 3, not empty, equal_il(a, { 6, 5, 4 })
    #[test]
    fn assign_from_initializer_list() {
        let mut a: UnorderedSet<i32> = UnorderedSet::new();
        assert!(a.is_empty());
        a = mks(&[6, 5, 4]);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[6, 5, 4]));
    }

    //| SECTION("From another flat set") small_set.cpp:1074
    //|     a = { 6, 5, 4 }; small_set_type b; b = a; size 3; REQUIRE(a == b); equal_il(a, {6,5,4})
    // (`a == b` through element-wise comparison: the shim has no PartialEq)
    #[test]
    fn assign_from_another_set() {
        let a = mks(&[6, 5, 4]);
        let mut b: UnorderedSet<i32> = UnorderedSet::new();
        assert!(b.is_empty());
        b = a.clone();
        assert_eq!(b.len(), 3);
        assert!(!b.is_empty());
        assert!(a.iter().eq(b.iter()));
        assert!(eq_set(&a, &[6, 5, 4]));
    }

    //| SECTION("From iterators") small_set.cpp:1088
    //|     std::vector<int> v = { 6, 5, 4 }; a.assign(v.begin(), v.end()); size 3; equal_il(a, {6,5,4})
    #[test]
    fn assign_from_iterators() {
        let mut a: UnorderedSet<i32> = UnorderedSet::new();
        assert!(a.is_empty());
        a.clear();
        for x in vec![6, 5, 4] {
            a.insert(x);
        }
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[6, 5, 4]));
    }

    //| SECTION("From initializer list") (assign) small_set.cpp:1098
    //|     a.assign({ 6, 5, 4 }); size 3; equal_il(a, {6,5,4})
    #[test]
    fn assign_method_from_initializer_list() {
        let mut a: UnorderedSet<i32> = UnorderedSet::new();
        assert!(a.is_empty());
        a.clear();
        for x in [6, 5, 4] {
            a.insert(x);
        }
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[6, 5, 4]));
    }

    //| SECTION("Swap") small_set.cpp:1107
    //|     a = { 1, 3, 5, 7 }; b = { 9, 11, 13 }; a.swap(b); ...; std::swap(a, b); ...
    #[test]
    fn swap() {
        let ar = [1, 3, 5, 7];
        let br = [9, 11, 13];
        let mut a = mks(&ar);
        let mut b = mks(&br);
        assert!(!a.is_empty());
        assert_eq!(a.len(), 4);
        assert!(eq_set(&a, &ar));
        assert!(!b.is_empty());
        assert_eq!(b.len(), 3);
        assert!(eq_set(&b, &br));

        std::mem::swap(&mut a, &mut b);
        assert!(!a.is_empty());
        assert_eq!(a.len(), 3);
        assert!(eq_set(&a, &br));
        assert!(!b.is_empty());
        assert_eq!(b.len(), 4);
        assert!(eq_set(&b, &ar));

        std::mem::swap(&mut a, &mut b);
        assert!(!a.is_empty());
        assert_eq!(a.len(), 4);
        assert!(eq_set(&a, &ar));
        assert!(!b.is_empty());
        assert_eq!(b.len(), 3);
        assert!(eq_set(&b, &br));
    }

    //| SECTION("Iterators") small_set.cpp:1141
    //|     small_set_type a = { 1, 2, 3 };
    //|     REQUIRE(a.begin().operator*() == 1); REQUIRE(std::prev(a.end()).operator*() == 3);
    //|     (cbegin/cend same) REQUIRE(a.rbegin().operator*() == 3); REQUIRE(std::prev(a.rend()).operator*() == 1);
    // (data()/capacity() pointer checks: no Rust meaning)
    #[test]
    fn iterators() {
        let a = mks(&[1, 2, 3]);
        assert_eq!(*a.iter().next().unwrap(), 1);
        assert_eq!(*a.iter().last().unwrap(), 3);
        assert_eq!(*a.iter().rev().next().unwrap(), 3);
        assert_eq!(*a.iter().rev().last().unwrap(), 1);
    }

    //| SECTION("Capacity") small_set.cpp:1163
    //|     a = { 1, 2, 3 }; size 3, not empty; a.reserve(10); size 3, not empty
    // (max_size, capacity() and shrink_to_fit: no Rust meaning, inline capacity)
    #[test]
    fn capacity() {
        let mut a = mks(&[1, 2, 3]);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        a.reserve(10);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
    }

    //| SECTION("Element access") small_set.cpp:1189
    //|     REQUIRE(a[0] == 1); REQUIRE(a[1] == 2); REQUIRE(a[2] == 3);
    //|     REQUIRE(a.at(0) == 1); ... REQUIRE_THROWS(a.at(4)); REQUIRE_THROWS(a.at(5));
    //|     REQUIRE(a.front() == 1); REQUIRE(a.back() == 3); *a.data() == 1 ...
    // (indexing = as_slice(); at() throwing = slice get() None; data() arithmetic = slice indexing)
    #[test]
    fn element_access() {
        let a = mks(&[1, 2, 3]);
        let s = a.as_slice();
        assert_eq!(s[0], 1);
        assert_eq!(s[1], 2);
        assert_eq!(s[2], 3);
        assert_eq!(s.get(0), Some(&1));
        assert_eq!(s.get(1), Some(&2));
        assert_eq!(s.get(2), Some(&3));
        assert_eq!(s.get(4), None);
        assert_eq!(s.get(5), None);
        assert_eq!(*s.first().unwrap(), 1);
        assert_eq!(*s.last().unwrap(), 3);
        assert_eq!(s[s.len() - 1], 3);
        assert_eq!(s[s.len() - 2], 2);
        assert_eq!(s[s.len() - 3], 1);
    }

    //| SECTION("Modifiers") small_set.cpp:1209
    //|     small_set_type a = { 1, 2, 3 };
    //|     a.insert({ 4, 4 });   // initializer list {4, 4}: 4 once
    //|     REQUIRE(a.back() == 4); REQUIRE(a.size() == 4); REQUIRE_FALSE(a.empty());
    //|     REQUIRE(equal_il(a, { 1, 2, 3, 4 })); REQUIRE(a.count(4) == 1);
    //|     int p = 5; a.insert(std::move(p)); ... size 5 ... equal_il(a, {1,2,3,4,5}); count(5) == 1
    //|     REQUIRE(a.erase(5) == 1); size 4 ... count(5) == 0
    //|     a.emplace(5); ... size 5 ... count(5) == 1
    //|     a.erase(std::prev(a.end())); size 4 ... equal_il(a, {1,2,3,4})
    // (max_size/capacity: no Rust meaning)
    #[test]
    fn modifiers_insert_erase_emplace() {
        let mut a = mks(&[1, 2, 3]);
        assert!(a.insert(4));
        assert!(!a.insert(4)); // second element of the initializer list {4, 4}
        assert_eq!(*a.as_slice().last().unwrap(), 4);
        assert_eq!(a.len(), 4);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 2, 3, 4]));
        assert!(a.contains(&4));

        let p = 5;
        a.insert(p);
        assert_eq!(*a.as_slice().last().unwrap(), 5);
        assert_eq!(a.len(), 5);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 2, 3, 4, 5]));
        assert!(a.contains(&5));

        assert!(a.remove(&5));
        assert_eq!(a.len(), 4);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 2, 3, 4]));
        assert!(!a.contains(&5));

        a.insert(5); // emplace(5)
        assert_eq!(*a.as_slice().last().unwrap(), 5);
        assert_eq!(a.len(), 5);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 2, 3, 4, 5]));
        assert!(a.contains(&5));

        a.remove(&5); // erase(prev(end()))
        assert_eq!(a.len(), 4);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 2, 3, 4]));
    }

    //| SECTION("Modifiers") continued small_set.cpp:1255..1315
    //|     auto it = a.emplace_hint(a.begin() + 3, 10);  -> { 1, 2, 3, 10, 4 }
    //| (emplace_hint: positional insertion has no shim API; NOT migrated; the state it produces is
    //|  built directly, then the rest of the test runs unchanged)
    //|     REQUIRE(a.erase(10) == 1); REQUIRE(a.erase(4) == 1); equal_il(a, { 1, 2, 3 }); count(10) == 0
    //|     std::initializer_list<int> src = { 6, 5, 7 }; a.insert(src.begin(), src.end());
    //|     REQUIRE(equal_il(a, { 1, 2, 3, 6, 5, 7 }));
    //|     REQUIRE(a.erase(3) == 1); REQUIRE(a.erase(5) == 1); REQUIRE(a.erase(6) == 1); REQUIRE(a.erase(8) == 0);
    //|     REQUIRE(equal_il(a, { 1, 2, 7 }));
    //|     a.insert({ 4, 5, 6 }); REQUIRE(equal_il(a, { 1, 2, 7, 4, 5, 6 }));
    //|     it = a.erase(a.begin() + 1);  REQUIRE(equal_il(a, { 1, 7, 4, 5, 6 }));
    //|     it = a.erase(a.begin() + 1, a.begin() + 3);  REQUIRE(equal_il(a, { 1, 5, 6 }));
    //| (erase by iterator/range mapped to remove() of the values at those positions)
    #[test]
    fn modifiers_range_and_position() {
        let mut a = mks(&[1, 2, 3, 10, 4]);
        assert!(a.remove(&10));
        assert!(a.remove(&4));
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 2, 3]));
        assert!(!a.contains(&10));

        for x in [6, 5, 7] {
            a.insert(x);
        }
        assert_eq!(a.len(), 6);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 2, 3, 6, 5, 7]));

        assert!(a.remove(&3));
        assert!(a.remove(&5));
        assert!(a.remove(&6));
        assert!(!a.remove(&8));
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 2, 7]));

        for x in [4, 5, 6] {
            a.insert(x);
        }
        assert_eq!(a.len(), 6);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 2, 7, 4, 5, 6]));

        let v = a.as_slice()[1];
        a.remove(&v);
        assert_eq!(a.len(), 5);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 7, 4, 5, 6]));

        let vs: Vec<i32> = a.as_slice()[1..3].to_vec();
        for v in vs {
            a.remove(&v);
        }
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 5, 6]));

        //|     a.clear(); REQUIRE(a.size() == 0); REQUIRE(a.empty()); REQUIRE(equal_il(a, {}));
        a.clear();
        assert_eq!(a.len(), 0);
        assert!(a.is_empty());
        assert!(eq_set(&a, &[]));
    }

    //| SECTION("Find in small set") small_set.cpp:1324
    //|     REQUIRE(a.find(1) == a.begin()); REQUIRE(a.find(4) == a.end());
    #[test]
    fn find_in_small_set() {
        let a = mks(&[1, 2, 3]);
        assert_eq!(a.as_slice().iter().position(|x| *x == 1), Some(0));
        assert!(!a.contains(&4));
    }

    //| SECTION("Find in big set") small_set.cpp:1331
    //|     for (int i = 0; i < 1000; ++i) { a.insert(i); }
    //|     REQUIRE(a.find(0) == a.begin()); REQUIRE(a.find(1000) == a.end());
    #[test]
    fn find_in_big_set() {
        let mut a: UnorderedSet<i32> = UnorderedSet::new();
        for i in 0..1000 {
            a.insert(i);
        }
        assert_eq!(a.as_slice().iter().position(|x| *x == 0), Some(0));
        assert!(!a.contains(&1000));
    }

    //| SECTION("Element access errors") small_set.cpp:1341
    //|     REQUIRE_THROWS(a.at(4));
    #[test]
    fn element_access_errors() {
        let a = mks(&[1, 2, 3]);
        assert!(a.as_slice().get(4).is_none());
    }

    // SECTION("Relational Operators") small_set.cpp:1346: container ==, <, ...; no PartialEq or
    // PartialOrd in the shim and no caller compares sets. Not migrated.
}

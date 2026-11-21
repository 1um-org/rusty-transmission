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

//|TEST_CASE("Small Unordered Map") {
mod unordered_map {
    use super::*;

    //|        SECTION("Default") {
    //|            small_map_type a;
    //|            REQUIRE(a.empty());
    //|            REQUIRE(equal_il(a, {}));
    //|        }
    #[test]
    fn constructor_default() {
        let a: UnorderedMap<i32, i32> = UnorderedMap::new();
        assert!(a.is_empty());
        assert!(eq_map(&a, &[]));
    }

    //|        SECTION("Allocator") {
    //|            std::allocator<int> alloc;
    //|            small_map_type a(alloc);
    //|            REQUIRE(a.empty());
    //|            REQUIRE(equal_il(a, {}));
    //|            REQUIRE(a.get_allocator() == alloc);
    //|        }
    // "Allocator": no Rust meaning (no allocator parameter, no get_allocator).

    //|        SECTION("From Iterators") {
    //|            std::allocator<std::pair<int, int>> alloc;
    //|            std::vector<std::pair<int, int>> dv = {
    //|                { 4, 5 },
    //|                { 5, 6 },
    //|                { 7, 8 }
    //|            };
    //|            small_map_type d(dv.begin(), dv.end(), alloc);
    //|            REQUIRE(d.size() == 3);
    //|            REQUIRE_FALSE(d.empty());
    //|            REQUIRE(equal_il(
    //|                d,
    //|                {
    //|                    { 4, 5 },
    //|                    { 5, 6 },
    //|                    { 7, 8 }
    //|            }));
    //|            REQUIRE(d.get_allocator() == alloc);
    //|        }
    // get_allocator check: no Rust meaning.
    #[test]
    fn constructor_from_iterators() {
        let dv = vec![(4, 5), (5, 6), (7, 8)];
        let d: UnorderedMap<i32, i32> = dv.into_iter().collect();
        assert_eq!(d.len(), 3);
        assert!(!d.is_empty());
        assert!(eq_map(&d, &[(4, 5), (5, 6), (7, 8)]));
    }

    //|        SECTION("From initializer list") {
    //|            small_map_type e = {
    //|                { 1, 2 },
    //|                { 2, 3 }
    //|            };
    //|            REQUIRE(e.size() == 2);
    //|            REQUIRE_FALSE(e.empty());
    //|            REQUIRE(equal_il(
    //|                e,
    //|                {
    //|                    { 1, 2 },
    //|                    { 2, 3 }
    //|            }));
    #[test]
    fn constructor_from_initializer_list() {
        let e = mk(&[(1, 2), (2, 3)]);
        assert_eq!(e.len(), 2);
        assert!(!e.is_empty());
        assert!(eq_map(&e, &[(1, 2), (2, 3)]));
    }

    //|        SECTION("From initializer list") {
    //|            small_map_type a;
    //|            REQUIRE(a.empty());
    //|            a = {
    //|                { 6, 7 },
    //|                { 5, 4 },
    //|                { 4, 5 }
    //|            };
    //|            REQUIRE(a.size() == 3);
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(equal_il(
    //|                a,
    //|                {
    //|                    { 6, 7 },
    //|                    { 5, 4 },
    //|                    { 4, 5 }
    //|            }));
    //|        }
    #[test]
    fn assign_from_initializer_list() {
        let mut a: UnorderedMap<i32, i32> = UnorderedMap::new();
        assert!(a.is_empty());
        a = mk(&[(6, 7), (5, 4), (4, 5)]);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(6, 7), (5, 4), (4, 5)]));
    }

    //|        SECTION("From another flat map") {
    //|            small_map_type a;
    //|            REQUIRE(a.empty());
    //|            a = {
    //|                { 6, 7 },
    //|                { 5, 6 },
    //|                { 4, 5 }
    //|            };
    //|
    //|            small_map_type b;
    //|            REQUIRE(b.empty());
    //|            b = a;
    //|            REQUIRE(b.size() == 3);
    //|            REQUIRE_FALSE(b.empty());
    //|            REQUIRE(a == b);
    //|            REQUIRE(equal_il(
    //|                a,
    //|                {
    //|                    { 6, 7 },
    //|                    { 5, 6 },
    //|                    { 4, 5 }
    //|            }));
    //|        }
    // `a == b`: the shim has no PartialEq; compared element-wise through eq_map, same meaning.
    #[test]
    fn assign_from_another_map() {
        let a = mk(&[(6, 7), (5, 6), (4, 5)]);
        let mut b: UnorderedMap<i32, i32> = UnorderedMap::new();
        assert!(b.is_empty());
        b = a.clone();
        assert_eq!(b.len(), 3);
        assert!(!b.is_empty());
        assert!(eq_map(
            &b,
            &a.iter().map(|(k, v)| (*k, *v)).collect::<Vec<_>>()
        ));
        assert!(eq_map(&a, &[(6, 7), (5, 6), (4, 5)]));
    }

    //|        SECTION("From iterators") {
    //|            small_map_type a;
    //|            REQUIRE(a.empty());
    //|            std::vector<std::pair<int, int>> v = {
    //|                { 6, 4 },
    //|                { 5, 6 },
    //|                { 4, 6 }
    //|            };
    //|            a.assign(v.begin(), v.end());
    //|            REQUIRE(a.size() == 3);
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(equal_il(
    //|                a,
    //|                {
    //|                    { 6, 4 },
    //|                    { 5, 6 },
    //|                    { 4, 6 }
    //|            }));
    //|        }
    // assign = clear + insert each element; the shim has no assign method.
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

    //|        SECTION("From initializer list") {
    //|            small_map_type a;
    //|            REQUIRE(a.empty());
    //|            a.assign({
    //|                { 6, 5 },
    //|                { 5, 2 },
    //|                { 4, 2 }
    //|            });
    //|            REQUIRE(a.size() == 3);
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(equal_il(
    //|                a,
    //|                {
    //|                    { 6, 5 },
    //|                    { 5, 2 },
    //|                    { 4, 2 }
    //|            }));
    //|        }
    // assign = clear + insert each element; the shim has no assign method.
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

    //|        SECTION("Swap") {
    //|            small_map_type a = {
    //|                { 1, 2 },
    //|                { 3, 4 },
    //|                { 5, 6 },
    //|                { 7, 8 }
    //|            };
    //|            small_map_type b = {
    //|                {  9, 10 },
    //|                { 11, 12 },
    //|                { 13, 14 }
    //|            };
    //|
    //|            std::initializer_list<std::pair<const int, int>> ar = {
    //|                { 1, 2 },
    //|                { 3, 4 },
    //|                { 5, 6 },
    //|                { 7, 8 }
    //|            };
    //|            std::initializer_list<std::pair<const int, int>> br = {
    //|                {  9, 10 },
    //|                { 11, 12 },
    //|                { 13, 14 }
    //|            };
    //|
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(a.size() == 4);
    //|            REQUIRE(equal_il(a, ar));
    //|            REQUIRE_FALSE(b.empty());
    //|            REQUIRE(b.size() == 3);
    //|            REQUIRE(equal_il(b, br));
    //|
    //|            a.swap(b);
    //|
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(a.size() == 3);
    //|            REQUIRE(equal_il(a, br));
    //|            REQUIRE_FALSE(b.empty());
    //|            REQUIRE(b.size() == 4);
    //|            REQUIRE(equal_il(b, ar));
    //|
    //|            std::swap(a, b);
    //|
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(a.size() == 4);
    //|            REQUIRE(equal_il(a, ar));
    //|            REQUIRE_FALSE(b.empty());
    //|            REQUIRE(b.size() == 3);
    //|            REQUIRE(equal_il(b, br));
    //|        }
    // Both a.swap(b) and std::swap(a, b) map to std::mem::swap.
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

    //|    SECTION("Iterators") {
    //|        small_map_type a = {
    //|            { 1, 2 },
    //|            { 2, 3 },
    //|            { 3, 3 }
    //|        };
    //|
    //|        REQUIRE(a.begin().operator->() == a.data());
    //|        REQUIRE(a.end().operator->() == a.data() + a.size());
    //|        REQUIRE_FALSE(a.end().operator->() == a.data() + a.capacity());
    //|        REQUIRE(a.begin()->first == 1);
    //|        REQUIRE(std::prev(a.end())->first == 3);
    //|
    //|        REQUIRE(a.cbegin().operator->() == a.data());
    //|        REQUIRE(a.cend().operator->() == a.data() + a.size());
    //|        REQUIRE_FALSE(a.cend().operator->() == a.data() + a.capacity());
    //|        REQUIRE(a.cbegin()->first == 1);
    //|        REQUIRE(std::prev(a.cend())->first == 3);
    //|
    //|        REQUIRE(a.rbegin()->first == 3);
    //|        REQUIRE(std::prev(a.rend())->first == 1);
    //|
    //|        REQUIRE(a.crbegin()->first == 3);
    //|        REQUIRE(std::prev(a.crend())->first == 1);
    // data()/capacity() pointer checks: no Rust meaning; our iter() is not double-ended, so the
    // last/reverse checks use last() and a collected Vec.
    #[test]
    fn iterators() {
        let a = mk(&[(1, 2), (2, 3), (3, 3)]);
        assert_eq!(*a.iter().next().unwrap().0, 1);
        assert_eq!(*a.iter().last().unwrap().0, 3);
        let rev: Vec<i32> = a
            .iter()
            .map(|(k, _)| *k)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        assert_eq!(rev[0], 3);
        assert_eq!(*rev.last().unwrap(), 1);
    }

    //|    SECTION("Capacity") {
    //|        small_map_type a = {
    //|            { 1, 1 },
    //|            { 2, 2 },
    //|            { 3, 3 }
    //|        };
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(a.capacity() == 5);
    //|
    //|        a.reserve(10);
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(a.capacity() >= 10);
    //|
    //|        a.shrink_to_fit();
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(a.capacity() == 5);
    //|
    //|        a.shrink_to_fit();
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(a.capacity() == (std::max)(size_t(5), a.size()));
    // max_size, capacity() == 5 (inline capacity) and shrink_to_fit: no Rust meaning, inline capacity
    // is a small-vector property the shim does not have.
    #[test]
    fn capacity() {
        let mut a = mk(&[(1, 1), (2, 2), (3, 3)]);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        a.reserve(10);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
    }

    //|    SECTION("Element access") {
    //|        small_map_type a = {
    //|            { 1, 1 },
    //|            { 2, 2 },
    //|            { 3, 3 }
    //|        };
    //|        REQUIRE(a[1] == 1);
    //|        REQUIRE(a[2] == 2);
    //|        REQUIRE(a[3] == 3);
    //|        REQUIRE(a.at(1) == 1);
    //|        REQUIRE(a.at(2) == 2);
    //|        REQUIRE(a.at(3) == 3);
    //|        REQUIRE_THROWS(a.at(4));
    //|        REQUIRE_THROWS(a.at(5));
    //|        REQUIRE(a.front().first == 1);
    //|        REQUIRE(a.back().first == 3);
    //|        REQUIRE(a.data()->first == 1);
    //|        REQUIRE((a.data() + 1)->first == 2);
    //|        REQUIRE((a.data() + 2)->first == 3);
    //|        REQUIRE((a.data() + a.size() - 1)->first == 3);
    //|        REQUIRE((a.data() + a.size() - 2)->first == 2);
    //|        REQUIRE((a.data() + a.size() - 3)->first == 1);
    // at() throwing = get() returning None; operator[] = entry_or_default; data() + i = iter().nth(i).
    #[test]
    fn element_access() {
        let mut a = mk(&[(1, 1), (2, 2), (3, 3)]);
        assert_eq!(*a.entry_or_default(1), 1);
        assert_eq!(*a.entry_or_default(2), 2);
        assert_eq!(*a.entry_or_default(3), 3);
        assert_eq!(a.get(&1), Some(&1));
        assert_eq!(a.get(&2), Some(&2));
        assert_eq!(a.get(&3), Some(&3));
        assert_eq!(a.get(&4), None);
        assert_eq!(a.get(&5), None);
        assert_eq!(*a.iter().next().unwrap().0, 1);
        assert_eq!(*a.iter().last().unwrap().0, 3);
        assert_eq!(*a.iter().next().unwrap().0, 1); // data()->first
        assert_eq!(*a.iter().nth(1).unwrap().0, 2); // (data() + 1)->first
        assert_eq!(*a.iter().nth(2).unwrap().0, 3); // (data() + 2)->first
        assert_eq!(*a.iter().nth(a.len() - 1).unwrap().0, 3); // (data() + size() - 1)->first
        assert_eq!(*a.iter().nth(a.len() - 2).unwrap().0, 2); // (data() + size() - 2)->first
        assert_eq!(*a.iter().nth(a.len() - 3).unwrap().0, 1); // (data() + size() - 3)->first
    }

    //|    SECTION("Modifiers") {
    //|        small_map_type a = {
    //|            { 1, 1 },
    //|            { 2, 2 },
    //|            { 3, 3 }
    //|        };
    //|        a.insert({ 4, 4 });
    //|        REQUIRE(a.back().first == 4);
    //|        REQUIRE(a.size() == 4);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 2, 2 },
    //|                { 3, 3 },
    //|                { 4, 4 }
    //|        }));
    //|        REQUIRE(a.count(4) == 1);
    //|
    //|        // NOLINTNEXTLINE(performance-move-const-arg)
    //|        auto p = std::make_pair(5, 5);
    //|        a.insert(std::move(p));
    //|        REQUIRE(a.back().first == 5);
    //|        REQUIRE(a.size() == 5);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 2, 2 },
    //|                { 3, 3 },
    //|                { 4, 4 },
    //|                { 5, 5 }
    //|        }));
    //|        REQUIRE(a.count(5) == 1);
    //|
    //|        REQUIRE(a.erase(5) == 1);
    //|        REQUIRE(a.size() == 4);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 2, 2 },
    //|                { 3, 3 },
    //|                { 4, 4 }
    //|        }));
    //|        REQUIRE(a.count(5) == 0);
    //|
    //|        a.emplace(5, 5);
    //|        REQUIRE(a.back().first == 5);
    //|        REQUIRE(a.size() == 5);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 2, 2 },
    //|                { 3, 3 },
    //|                { 4, 4 },
    //|                { 5, 5 }
    //|        }));
    //|        REQUIRE(a.count(5) == 1);
    //|
    //|        a.erase(std::prev(a.end()));
    //|        REQUIRE(a.size() == 4);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 2, 2 },
    //|                { 3, 3 },
    //|                { 4, 4 }
    //|        }));
    // max_size/capacity checks: no Rust meaning; count() = contains_key; erase(key) = remove;
    // erase(std::prev(a.end())) = removal of the last element.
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

        let last = *a.iter().last().unwrap().0; // erase(std::prev(a.end()))
        a.remove(&last);
        assert_eq!(a.len(), 4);
        assert!(!a.is_empty());
        assert!(eq_map(&a, &[(1, 1), (2, 2), (3, 3), (4, 4)]));
    }

    //|        auto it = a.emplace_hint(a.begin() + 3, 10, 10);
    //|        REQUIRE(it->first == (a.begin() + 3)->first);
    //|        REQUIRE(a.back().first == 4);
    //|        REQUIRE(a.size() == 5);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                {  1,  1 },
    //|                {  2,  2 },
    //|                {  3,  3 },
    //|                { 10, 10 },
    //|                {  4,  4 }
    //|        }));
    //|        REQUIRE(a.count(10) == 1);
    //|
    //|        REQUIRE(a.erase(10) == 1);
    //|        REQUIRE(a.erase(4) == 1);
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 2, 2 },
    //|                { 3, 3 }
    //|        }));
    //|        REQUIRE(a.count(10) == 0);
    //|
    //|        std::initializer_list<std::pair<const int, int>> src = {
    //|            { 6, 6 },
    //|            { 5, 5 },
    //|            { 7, 7 }
    //|        };
    //|        a.insert(src.begin(), src.end());
    //|        REQUIRE(a.size() == 6);
    //|        REQUIRE(a.max_size() >= 6);
    //|        REQUIRE(a.capacity() >= 6);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 2, 2 },
    //|                { 3, 3 },
    //|                { 6, 6 },
    //|                { 5, 5 },
    //|                { 7, 7 }
    //|        }));
    //|
    //|        REQUIRE(a.erase(3) == 1);
    //|        REQUIRE(a.erase(5) == 1);
    //|        REQUIRE(a.erase(6) == 1);
    //|        REQUIRE(a.erase(8) == 0);
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 3);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 2, 2 },
    //|                { 7, 7 }
    //|        }));
    //|
    //|        a.insert({
    //|            { 4, 4 },
    //|            { 5, 5 },
    //|            { 6, 6 }
    //|        });
    //|        REQUIRE(a.size() == 6);
    //|        REQUIRE(a.max_size() > 6);
    //|        REQUIRE(a.capacity() >= 6);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 2, 2 },
    //|                { 7, 7 },
    //|                { 4, 4 },
    //|                { 5, 5 },
    //|                { 6, 6 }
    //|        }));
    //|
    // emplace_hint: positional insertion has no shim API (the shim only appends); NOT migrated.
    // The state it produces is built directly and the rest of the test runs unchanged.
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
        assert!(eq_map(
            &a,
            &[(1, 1), (2, 2), (3, 3), (6, 6), (5, 5), (7, 7)]
        ));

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
        assert!(eq_map(
            &a,
            &[(1, 1), (2, 2), (7, 7), (4, 4), (5, 5), (6, 6)]
        ));
    }

    //|        it = a.erase(a.begin() + 1);
    //|        REQUIRE(it == a.begin() + 1);
    //|        REQUIRE(a.size() == 5);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 7, 7 },
    //|                { 4, 4 },
    //|                { 5, 5 },
    //|                { 6, 6 }
    //|        }));
    //|
    //|        it = a.erase(a.begin() + 1, a.begin() + 3);
    //|        REQUIRE(it == a.begin() + 1);
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 5, 5 },
    //|                { 6, 6 }
    //|        }));
    //|
    // erase by iterator / range: no shim API; mapped to remove() of the key(s) at those positions;
    // returned-iterator checks: no Rust meaning.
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

    //|        bool ok = false;
    //|        std::tie(it, ok) = a.try_emplace(1, 8);
    //|        REQUIRE_FALSE(ok);
    //|        REQUIRE(it == a.begin());
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 5, 5 },
    //|                { 6, 6 }
    //|        }));
    //|
    //|        std::tie(it, ok) = a.try_emplace(2, 2);
    //|        REQUIRE(ok);
    //|        REQUIRE(it == std::prev(a.end()));
    //|        REQUIRE(a.size() == 4);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 1 },
    //|                { 5, 5 },
    //|                { 6, 6 },
    //|                { 2, 2 }
    //|        }));
    //|
    //|        it = a.try_emplace(a.begin() + 2, 10, 10);
    //|        REQUIRE(it == a.begin() + 2);
    //|        REQUIRE(a.size() == 5);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                {  1,  1 },
    //|                {  5,  5 },
    //|                { 10, 10 },
    //|                {  6,  6 },
    //|                {  2,  2 }
    //|        }));
    //|        REQUIRE(a.erase(10) == 1);
    //|
    //|        std::tie(it, ok) = a.insert_or_assign(1, 8);
    //|        REQUIRE_FALSE(ok);
    //|        REQUIRE(it == a.begin());
    //|        REQUIRE(a.size() == 4);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 8 },
    //|                { 5, 5 },
    //|                { 6, 6 },
    //|                { 2, 2 }
    //|        }));
    //|
    //|        std::tie(it, ok) = a.insert_or_assign(3, 3);
    //|        REQUIRE(ok);
    //|        REQUIRE(it == std::prev(a.end()));
    //|        REQUIRE(a.size() == 5);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                { 1, 8 },
    //|                { 5, 5 },
    //|                { 6, 6 },
    //|                { 2, 2 },
    //|                { 3, 3 }
    //|        }));
    //|
    // The hint variant try_emplace(a.begin() + 2, 10, 10) and its erase(10) are not migrated
    // (positional insertion); the rest runs unchanged. Iterator `it` results: ok flag = try_emplace result
    // or insert()==None; position = key index in iter().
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

    //|        it = a.insert_or_assign(a.begin() + 2, 10, 10);
    //|        REQUIRE(it == a.begin() + 2);
    //|        REQUIRE(a.size() == 6);
    //|        REQUIRE(a.max_size() > 6);
    //|        REQUIRE(a.capacity() >= 6);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                {  1,  8 },
    //|                {  5,  5 },
    //|                { 10, 10 },
    //|                {  6,  6 },
    //|                {  2,  2 },
    //|                {  3,  3 }
    //|        }));
    //|
    //|        it = a.insert_or_assign(a.begin() + 3, 10, 12);
    //|        REQUIRE(it == a.begin() + 2);
    //|        REQUIRE(a.size() == 6);
    //|        REQUIRE(a.max_size() > 6);
    //|        REQUIRE(a.capacity() >= 6);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(
    //|            a,
    //|            {
    //|                {  1,  8 },
    //|                {  5,  5 },
    //|                { 10, 12 },
    //|                {  6,  6 },
    //|                {  2,  2 },
    //|                {  3,  3 }
    //|        }));
    //|
    // insert_or_assign(hint, 10, 10) (new key at a position) is not migrated; its resulting state is built
    // directly. insert_or_assign(a.begin() + 3, 10, 12) on the existing key 10: the hint is irrelevant, the
    // shim replaces in place and keeps the position.
    #[test]
    fn modifiers_insert_or_assign_existing_key() {
        let mut a = mk(&[(1, 8), (5, 5), (10, 10), (6, 6), (2, 2), (3, 3)]);
        let ok = a.insert(10, 12).is_none();
        assert!(!ok);
        assert_eq!(a.iter().position(|(k, _)| *k == 10), Some(2)); // it == a.begin() + 2
        assert_eq!(a.len(), 6);
        assert!(!a.is_empty());
        assert!(eq_map(
            &a,
            &[(1, 8), (5, 5), (10, 12), (6, 6), (2, 2), (3, 3)]
        ));
    }

    //|        a.clear();
    //|        // NOLINTNEXTLINE(readability-container-size-empty)
    //|        REQUIRE(a.size() == 0);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE(a.empty());
    //|        REQUIRE(equal_il(a, {}));
    // State at this point built directly (it is the end state of the previous test).
    #[test]
    fn modifiers_clear() {
        let mut a = mk(&[(1, 8), (5, 5), (10, 12), (6, 6), (2, 2), (3, 3)]);
        a.clear();
        assert_eq!(a.len(), 0);
        assert!(a.is_empty());
        assert!(eq_map(&a, &[]));
    }

    //|    SECTION("try_emplace() has no effect if didn't insert") {
    //|        struct A
    //|        {
    //|            A() = default;
    //|            A(A&& a) noexcept {
    //|                *this = std::move(a);
    //|            }
    //|            A(A const& a) {
    //|                *this = a;
    //|            }
    //|            A&
    //|            operator=(A&& a) noexcept {
    //|                moved = a.moved;
    //|                copied = a.copied;
    //|                a.moved = true;
    //|                return *this;
    //|            }
    //|            A&
    //|            operator=(A const& a) {
    //|                moved = a.moved;
    //|                copied = a.copied;
    //|                a.copied = true;
    //|                return *this;
    //|            }
    //|
    //|            mutable bool moved = false;
    //|            mutable bool copied = false;
    //|        };
    //|        small::map<int, A> a = {};
    //|
    //|        A obj = {};
    //|        a.try_emplace(1, obj);
    //|        REQUIRE(a.size() == 1);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE_FALSE(obj.moved);
    //|        REQUIRE(obj.copied);
    //|
    //|        obj = {};
    //|        a.try_emplace(2, std::move(obj));
    //|        REQUIRE(a.size() == 2);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(obj.moved);
    //|        REQUIRE_FALSE(obj.copied);
    //|
    //|        obj = {};
    //|        a.try_emplace(1, obj);
    //|        REQUIRE(a.size() == 2);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE_FALSE(obj.moved);
    //|        REQUIRE_FALSE(obj.copied);
    //|
    //|        obj = {};
    //|        a.try_emplace(2, std::move(obj));
    //|        REQUIRE(a.size() == 2);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE_FALSE(obj.moved);
    //|        REQUIRE_FALSE(obj.copied);
    //|    }
    // Uses small::map<int, A> (not unordered_map) and checks C++ copy/move flags of the argument; Rust
    // moves by value and has no copy/move observation. Not migrated.

    //|    SECTION("Element access errors") {
    //|        small_map_type a = {
    //|            { 1, 1 },
    //|            { 2, 2 },
    //|            { 3, 3 }
    //|        };
    //|        try {
    //|            a.at(4);
    //|        }
    //|        catch (std::exception& e) {
    //|            REQUIRE(
    //|                e.what()
    //|                == std::string_view("at(): cannot find element in vector map"));
    //|        }
    //|    }
    // The exception message has no Rust meaning (get() returns None, checked in element_access). Not migrated.

    //|    SECTION("Find in small map") {
    //|        small_map_type a = {
    //|            { 1, 1 },
    //|            { 2, 2 },
    //|            { 3, 3 }
    //|        };
    //|
    //|        REQUIRE(a.find(1) == a.begin());
    //|        REQUIRE(a.find(4) == a.end());
    #[test]
    fn find_in_small_map() {
        let a = mk(&[(1, 1), (2, 2), (3, 3)]);
        assert_eq!(a.get_key_value(&1), a.iter().next());
        assert_eq!(a.get_key_value(&4), None);
    }

    //|    SECTION("Find in big map") {
    //|        small_map_type a = {};
    //|        for (int i = 0; i < 1000; ++i) {
    //|            a[i] = i;
    //|        }
    //|
    //|        REQUIRE(a.find(0) == a.begin());
    //|        REQUIRE(a.find(1000) == a.end());
    #[test]
    fn find_in_big_map() {
        let mut a: UnorderedMap<i32, i32> = UnorderedMap::new();
        for i in 0..1000 {
            *a.entry_or_default(i) = i;
        }
        assert_eq!(a.get_key_value(&0), a.iter().next());
        assert_eq!(a.get_key_value(&1000), None);
    }

    //|    SECTION("Relational Operators") {
    //|        small_map_type a = {
    //|            { 1, 1 },
    //|            { 2, 2 },
    //|            { 3, 3 }
    //|        };
    //|        small_map_type b = {
    //|            { 2, 2 },
    //|            { 4, 4 },
    //|            { 5, 5 }
    //|        };
    //|
    //|        REQUIRE_FALSE(a == b);
    //|        REQUIRE(a != b);
    //|        REQUIRE(a < b);
    //|        REQUIRE(a <= b);
    //|        REQUIRE_FALSE(a > b);
    //|        REQUIRE_FALSE(a >= b);
    // ==, !=, <, <=, >, >= on the container: the shim implements no PartialEq/PartialOrd and no caller
    // compares maps. Not migrated.
}

//|TEST_CASE("Small Unordered Set") {
mod unordered_set {
    use super::*;

    fn mks(il: &[i32]) -> UnorderedSet<i32> {
        il.iter().copied().collect()
    }

    //|        SECTION("Default") {
    //|            small_set_type a;
    //|            REQUIRE(a.empty());
    //|            REQUIRE(equal_il(a, {}));
    //|        }
    #[test]
    fn constructor_default() {
        let a: UnorderedSet<i32> = UnorderedSet::new();
        assert!(a.is_empty());
        assert!(eq_set(&a, &[]));
    }

    //|        SECTION("Allocator") {
    //|            std::allocator<int> alloc;
    //|            small_set_type a(alloc);
    //|            REQUIRE(a.empty());
    //|            REQUIRE(equal_il(a, {}));
    //|            REQUIRE(a.get_allocator() == alloc);
    //|        }
    // "Allocator": no Rust meaning.

    //|        SECTION("From Iterators") {
    //|            std::allocator<int> alloc;
    //|            std::vector<int> dv = { 4, 5, 7 };
    //|            small_set_type d(dv.begin(), dv.end(), alloc);
    //|            REQUIRE(d.size() == 3);
    //|            REQUIRE_FALSE(d.empty());
    //|            REQUIRE(equal_il(d, { 4, 5, 7 }));
    //|            REQUIRE(d.get_allocator() == alloc);
    //|        }
    // get_allocator check: no Rust meaning.
    #[test]
    fn constructor_from_iterators() {
        let dv = vec![4, 5, 7];
        let d: UnorderedSet<i32> = dv.into_iter().collect();
        assert_eq!(d.len(), 3);
        assert!(!d.is_empty());
        assert!(eq_set(&d, &[4, 5, 7]));
    }

    //|        SECTION("From initializer list") {
    //|            small_set_type e = { 1, 2 };
    //|            REQUIRE(e.size() == 2);
    //|            REQUIRE_FALSE(e.empty());
    //|            REQUIRE(equal_il(e, { 1, 2 }));
    #[test]
    fn constructor_from_initializer_list() {
        let e = mks(&[1, 2]);
        assert_eq!(e.len(), 2);
        assert!(!e.is_empty());
        assert!(eq_set(&e, &[1, 2]));
    }

    //|        SECTION("From initializer list") {
    //|            small_set_type a;
    //|            REQUIRE(a.empty());
    //|            a = { 6, 5, 4 };
    //|            REQUIRE(a.size() == 3);
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(equal_il(a, { 6, 5, 4 }));
    //|        }
    #[test]
    fn assign_from_initializer_list() {
        let mut a: UnorderedSet<i32> = UnorderedSet::new();
        assert!(a.is_empty());
        a = mks(&[6, 5, 4]);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[6, 5, 4]));
    }

    //|        SECTION("From another flat set") {
    //|            small_set_type a;
    //|            REQUIRE(a.empty());
    //|            a = { 6, 5, 4 };
    //|
    //|            small_set_type b;
    //|            REQUIRE(b.empty());
    //|            b = a;
    //|            REQUIRE(b.size() == 3);
    //|            REQUIRE_FALSE(b.empty());
    //|            REQUIRE(a == b);
    //|            REQUIRE(equal_il(a, { 6, 5, 4 }));
    //|        }
    // `a == b` through element-wise comparison: the shim has no PartialEq.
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

    //|        SECTION("From iterators") {
    //|            small_set_type a;
    //|            REQUIRE(a.empty());
    //|            std::vector<int> v = { 6, 5, 4 };
    //|            a.assign(v.begin(), v.end());
    //|            REQUIRE(a.size() == 3);
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(equal_il(a, { 6, 5, 4 }));
    //|        }
    // assign = clear + insert each element; the shim has no assign method.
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

    //|        SECTION("From initializer list") {
    //|            small_set_type a;
    //|            REQUIRE(a.empty());
    //|            a.assign({ 6, 5, 4 });
    //|            REQUIRE(a.size() == 3);
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(equal_il(a, { 6, 5, 4 }));
    //|        }
    // assign = clear + insert each element; the shim has no assign method.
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

    //|        SECTION("Swap") {
    //|            small_set_type a = { 1, 3, 5, 7 };
    //|            small_set_type b = { 9, 11, 13 };
    //|
    //|            std::initializer_list<int> ar = { 1, 3, 5, 7 };
    //|            std::initializer_list<int> br = { 9, 11, 13 };
    //|
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(a.size() == 4);
    //|            REQUIRE(equal_il(a, ar));
    //|            REQUIRE_FALSE(b.empty());
    //|            REQUIRE(b.size() == 3);
    //|            REQUIRE(equal_il(b, br));
    //|
    //|            a.swap(b);
    //|
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(a.size() == 3);
    //|            REQUIRE(equal_il(a, br));
    //|            REQUIRE_FALSE(b.empty());
    //|            REQUIRE(b.size() == 4);
    //|            REQUIRE(equal_il(b, ar));
    //|
    //|            std::swap(a, b);
    //|
    //|            REQUIRE_FALSE(a.empty());
    //|            REQUIRE(a.size() == 4);
    //|            REQUIRE(equal_il(a, ar));
    //|            REQUIRE_FALSE(b.empty());
    //|            REQUIRE(b.size() == 3);
    //|            REQUIRE(equal_il(b, br));
    //|        }
    // Both a.swap(b) and std::swap(a, b) map to std::mem::swap.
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

    //|    SECTION("Iterators") {
    //|        small_set_type a = { 1, 2, 3 };
    //|
    //|        REQUIRE(a.begin().operator->() == a.data());
    //|        REQUIRE(a.end().operator->() == a.data() + a.size());
    //|        REQUIRE_FALSE(a.end().operator->() == a.data() + a.capacity());
    //|        REQUIRE(a.begin().operator*() == 1);
    //|        REQUIRE(std::prev(a.end()).operator*() == 3);
    //|
    //|        REQUIRE(a.cbegin().operator->() == a.data());
    //|        REQUIRE(a.cend().operator->() == a.data() + a.size());
    //|        REQUIRE_FALSE(a.cend().operator->() == a.data() + a.capacity());
    //|        REQUIRE(a.cbegin().operator*() == 1);
    //|        REQUIRE(std::prev(a.cend()).operator*() == 3);
    //|
    //|        REQUIRE(a.rbegin().operator*() == 3);
    //|        REQUIRE(std::prev(a.rend()).operator*() == 1);
    //|
    //|        REQUIRE(a.crbegin().operator*() == 3);
    //|        REQUIRE(std::prev(a.crend()).operator*() == 1);
    //|    }
    // data()/capacity() pointer checks: no Rust meaning.
    #[test]
    fn iterators() {
        let a = mks(&[1, 2, 3]);
        assert_eq!(*a.iter().next().unwrap(), 1);
        assert_eq!(*a.iter().last().unwrap(), 3);
        assert_eq!(*a.iter().rev().next().unwrap(), 3);
        assert_eq!(*a.iter().rev().last().unwrap(), 1);
    }

    //|    SECTION("Capacity") {
    //|        small_set_type a = { 1, 2, 3 };
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(a.capacity() == 5);
    //|
    //|        a.reserve(10);
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(a.capacity() >= 10);
    //|
    //|        a.shrink_to_fit();
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(a.capacity() == 5);
    //|
    //|        a.shrink_to_fit();
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(a.capacity() == (std::max)(size_t(5), a.size()));
    //|    }
    // max_size, capacity() and shrink_to_fit: no Rust meaning (inline capacity).
    #[test]
    fn capacity() {
        let mut a = mks(&[1, 2, 3]);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
        a.reserve(10);
        assert_eq!(a.len(), 3);
        assert!(!a.is_empty());
    }

    //|    SECTION("Element access") {
    //|        small_set_type a = { 1, 2, 3 };
    //|        REQUIRE(a[0] == 1);
    //|        REQUIRE(a[1] == 2);
    //|        REQUIRE(a[2] == 3);
    //|        REQUIRE(a.at(0) == 1);
    //|        REQUIRE(a.at(1) == 2);
    //|        REQUIRE(a.at(2) == 3);
    //|        REQUIRE_THROWS(a.at(4));
    //|        REQUIRE_THROWS(a.at(5));
    //|        REQUIRE(a.front() == 1);
    //|        REQUIRE(a.back() == 3);
    //|        REQUIRE(*a.data() == 1);
    //|        REQUIRE(*(a.data() + 1) == 2);
    //|        REQUIRE(*(a.data() + 2) == 3);
    //|        REQUIRE(*(a.data() + a.size() - 1) == 3);
    //|        REQUIRE(*(a.data() + a.size() - 2) == 2);
    //|        REQUIRE(*(a.data() + a.size() - 3) == 1);
    //|    }
    // indexing = as_slice(); at() throwing = slice get() None; data() + i = slice indexing.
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

    //|    SECTION("Modifiers") {
    //|        small_set_type a = { 1, 2, 3 };
    //|        a.insert({ 4, 4 });
    //|        REQUIRE(a.back() == 4);
    //|        REQUIRE(a.size() == 4);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 2, 3, 4 }));
    //|        REQUIRE(a.count(4) == 1);
    //|
    //|        // NOLINTNEXTLINE(performance-move-const-arg)
    //|        int p = 5;
    //|        a.insert(std::move(p));
    //|        REQUIRE(a.back() == 5);
    //|        REQUIRE(a.size() == 5);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 2, 3, 4, 5 }));
    //|        REQUIRE(a.count(5) == 1);
    //|
    //|        REQUIRE(a.erase(5) == 1);
    //|        REQUIRE(a.size() == 4);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 2, 3, 4 }));
    //|        REQUIRE(a.count(5) == 0);
    //|
    //|        a.emplace(5);
    //|        REQUIRE(a.back() == 5);
    //|        REQUIRE(a.size() == 5);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 2, 3, 4, 5 }));
    //|        REQUIRE(a.count(5) == 1);
    //|
    //|        a.erase(std::prev(a.end()));
    //|        REQUIRE(a.size() == 4);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 2, 3, 4 }));
    //|
    // max_size/capacity: no Rust meaning; erase(std::prev(a.end())) = removal of the last element.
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

        let last = *a.as_slice().last().unwrap(); // erase(std::prev(a.end()))
        a.remove(&last);
        assert_eq!(a.len(), 4);
        assert!(!a.is_empty());
        assert!(eq_set(&a, &[1, 2, 3, 4]));
    }

    //|        auto it = a.emplace_hint(a.begin() + 3, 10);
    //|        REQUIRE(it.operator*() == (a.begin() + 3).operator*());
    //|        REQUIRE(a.back() == 4);
    //|        REQUIRE(a.size() == 5);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 2, 3, 10, 4 }));
    //|        REQUIRE(a.count(10) == 1);
    //|
    //|        REQUIRE(a.erase(10) == 1);
    //|        REQUIRE(a.erase(4) == 1);
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() == 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 2, 3 }));
    //|        REQUIRE(a.count(10) == 0);
    //|
    //|        std::initializer_list<int> src = { 6, 5, 7 };
    //|        a.insert(src.begin(), src.end());
    //|        REQUIRE(a.size() == 6);
    //|        REQUIRE(a.max_size() >= 6);
    //|        REQUIRE(a.capacity() >= 6);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 2, 3, 6, 5, 7 }));
    //|
    //|        REQUIRE(a.erase(3) == 1);
    //|        REQUIRE(a.erase(5) == 1);
    //|        REQUIRE(a.erase(6) == 1);
    //|        REQUIRE(a.erase(8) == 0);
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 3);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 2, 7 }));
    //|
    //|        a.insert({ 4, 5, 6 });
    //|        REQUIRE(a.size() == 6);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 6);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 2, 7, 4, 5, 6 }));
    //|
    //|        it = a.erase(a.begin() + 1);
    //|        REQUIRE(it == a.begin() + 1);
    //|        REQUIRE(a.size() == 5);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 7, 4, 5, 6 }));
    //|
    //|        it = a.erase(a.begin() + 1, a.begin() + 3);
    //|        REQUIRE(it == a.begin() + 1);
    //|        REQUIRE(a.size() == 3);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE_FALSE(a.empty());
    //|        REQUIRE(equal_il(a, { 1, 5, 6 }));
    //|
    //|        a.clear();
    //|        // NOLINTNEXTLINE(readability-container-size-empty)
    //|        REQUIRE(a.size() == 0);
    //|        REQUIRE(a.max_size() > 5);
    //|        REQUIRE(a.capacity() >= 5);
    //|        REQUIRE(a.empty());
    //|        REQUIRE(equal_il(a, {}));
    //|    }
    // emplace_hint: positional insertion has no shim API; NOT migrated; the state it produces is built
    // directly, then the rest of the test runs unchanged. Erase by iterator/range is mapped to remove() of
    // the values at those positions.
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

        a.clear();
        assert_eq!(a.len(), 0);
        assert!(a.is_empty());
        assert!(eq_set(&a, &[]));
    }

    //|    SECTION("Find in small set") {
    //|        small_set_type a = { 1, 2, 3 };
    //|
    //|        REQUIRE(a.find(1) == a.begin());
    //|        REQUIRE(a.find(4) == a.end());
    //|    }
    #[test]
    fn find_in_small_set() {
        let a = mks(&[1, 2, 3]);
        assert_eq!(a.as_slice().iter().position(|x| *x == 1), Some(0));
        assert!(!a.contains(&4));
    }

    //|    SECTION("Find in big set") {
    //|        small_set_type a = {};
    //|        for (int i = 0; i < 1000; ++i) {
    //|            a.insert(i);
    //|        }
    //|
    //|        REQUIRE(a.find(0) == a.begin());
    //|        REQUIRE(a.find(1000) == a.end());
    #[test]
    fn find_in_big_set() {
        let mut a: UnorderedSet<i32> = UnorderedSet::new();
        for i in 0..1000 {
            a.insert(i);
        }
        assert_eq!(a.as_slice().iter().position(|x| *x == 0), Some(0));
        assert!(!a.contains(&1000));
    }

    //|    SECTION("Element access errors") {
    //|        small_set_type a = { 1, 2, 3 };
    //|        REQUIRE_THROWS(a.at(4));
    //|    }
    #[test]
    fn element_access_errors() {
        let a = mks(&[1, 2, 3]);
        assert!(a.as_slice().get(4).is_none());
    }

    //|    SECTION("Relational Operators") {
    //|        small_set_type a = { 1, 2, 3 };
    //|        small_set_type b = { 2, 4, 5 };
    //|
    //|        REQUIRE_FALSE(a == b);
    //|        REQUIRE(a != b);
    //|        REQUIRE(a < b);
    //|        REQUIRE(a <= b);
    //|        REQUIRE_FALSE(a > b);
    //|        REQUIRE_FALSE(a >= b);
    // Container ==, <, ...: no PartialEq or PartialOrd in the shim and no caller compares sets. Not migrated.
}

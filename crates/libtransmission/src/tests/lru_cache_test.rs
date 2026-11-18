// Eviction-order tests for tr_lru_cache (UNS-13b). Rust-only: no upstream counterpart.
use crate::lru_cache::tr_lru_cache;

type Cache = tr_lru_cache<u32, u32, 3>;

// Looks a key up through get() (which bumps its recency) and copies the value out.
fn touch(c: &mut Cache, k: u32) -> Option<u32> {
    c.get(&k).map(|v| *v)
}

fn put(c: &mut Cache, k: u32, v: u32) {
    *c.add(k) = v;
}

#[test]
fn lru_evicts_oldest_added_first() {
    let mut c = Cache::new();
    put(&mut c, 1, 10);
    put(&mut c, 2, 20);
    put(&mut c, 3, 30);
    put(&mut c, 4, 40);
    assert!(!c.contains(&1));
    assert!(c.contains(&2) && c.contains(&3) && c.contains(&4));
    put(&mut c, 5, 50);
    assert!(!c.contains(&2));
    assert!(c.contains(&3) && c.contains(&4) && c.contains(&5));
    assert_eq!(touch(&mut c, 4), Some(40));
    assert_eq!(touch(&mut c, 1), None);
}

#[test]
fn lru_get_refreshes_recency() {
    let mut c = Cache::new();
    put(&mut c, 1, 10);
    put(&mut c, 2, 20);
    put(&mut c, 3, 30);
    assert_eq!(touch(&mut c, 1), Some(10));
    put(&mut c, 4, 40);
    assert!(c.contains(&1));
    assert!(!c.contains(&2));
    assert_eq!(touch(&mut c, 3), Some(30));
    put(&mut c, 5, 50);
    // 1 was touched before 3, so 1 is now the oldest
    assert!(!c.contains(&1));
    assert!(c.contains(&3) && c.contains(&4) && c.contains(&5));
}

#[test]
fn lru_contains_does_not_refresh() {
    let mut c = Cache::new();
    put(&mut c, 1, 10);
    put(&mut c, 2, 20);
    put(&mut c, 3, 30);
    assert!(c.contains(&1));
    put(&mut c, 4, 40);
    assert!(!c.contains(&1));
}

#[test]
fn lru_erase_frees_slot_without_evicting() {
    let mut c = Cache::new();
    put(&mut c, 1, 10);
    put(&mut c, 2, 20);
    put(&mut c, 3, 30);
    c.erase(&2);
    assert!(!c.contains(&2));
    put(&mut c, 4, 40);
    assert!(c.contains(&1) && c.contains(&3) && c.contains(&4));
    put(&mut c, 5, 50);
    assert!(!c.contains(&1));
    assert!(c.contains(&3) && c.contains(&4) && c.contains(&5));
    c.erase(&99); // absent key: no-op
    assert!(c.contains(&3));
}

#[test]
fn lru_erase_if_removes_only_matches() {
    let mut c = Cache::new();
    put(&mut c, 1, 10);
    put(&mut c, 2, 20);
    put(&mut c, 3, 30);
    c.erase_if(&mut |k: &u32, v: &u32| *k % 2 == 1 && *v >= 10);
    assert!(!c.contains(&1) && !c.contains(&3));
    assert!(c.contains(&2));
    assert_eq!(touch(&mut c, 2), Some(20));
    // two free slots: two adds evict nothing
    put(&mut c, 7, 70);
    put(&mut c, 8, 80);
    assert!(c.contains(&2) && c.contains(&7) && c.contains(&8));
    put(&mut c, 9, 90);
    // 2 was touched after being added, 7 and 8 later still; oldest by sequence is 2
    assert!(!c.contains(&2));
}

#[test]
fn lru_clear_empties_and_new_adds_are_defaulted() {
    let mut c = Cache::new();
    put(&mut c, 1, 10);
    put(&mut c, 2, 20);
    c.clear();
    assert!(!c.contains(&1) && !c.contains(&2));
    assert_eq!(*c.add(5), 0);
    assert_eq!(touch(&mut c, 5), Some(0));
}

#[test]
fn lru_get_value_is_mutable_in_place() {
    let mut c = Cache::new();
    put(&mut c, 1, 10);
    *c.get(&1).unwrap() = 11;
    assert_eq!(touch(&mut c, 1), Some(11));
}

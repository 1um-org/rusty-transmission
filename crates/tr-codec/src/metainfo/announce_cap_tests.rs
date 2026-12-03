use super::{AnnounceList, MAX_ANNOUNCE_ENTRIES};

#[test]
fn add_caps_entries_at_limit() {
    let mut list = AnnounceList::new();
    let mut accepted = 0usize;
    for i in 0..(MAX_ANNOUNCE_ENTRIES + 44) {
        if list.add(&format!("https://t{i}.ex.com/announce"), 0) {
            accepted += 1;
        }
    }
    assert_eq!(accepted, MAX_ANNOUNCE_ENTRIES);
    assert_eq!(list.len(), MAX_ANNOUNCE_ENTRIES);
    assert!(!list.add("https://late.ex.com/announce", 0));
}

#[test]
fn add_rejects_duplicate_endpoint() {
    let mut list = AnnounceList::new();
    assert!(list.add("https://t.ex.com/announce", 0));
    assert!(!list.add("https://t.ex.com/announce", 1));
    assert_eq!(list.len(), 1);
}

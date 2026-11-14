use std::ffi::CString;
use tr_wildmat_sys::DoMatch;

fn m(text: &str, pat: &str) -> bool {
    let t = CString::new(text).unwrap();
    let p = CString::new(pat).unwrap();
    unsafe { DoMatch(t.as_ptr(), p.as_ptr()) > 0 }
}

#[test]
fn matches() {
    assert!(m("foo.torrent", "*.torrent"));
    assert!(m("abc", "a?c"));
    assert!(m("b", "[a-c]"));
    assert!(!m("foo.txt", "*.torrent"));
    assert!(!m("abd", "a?c"));
}

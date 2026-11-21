// PORT-01 (blocklist.rs row): the bin file size is converted with `usize::try_from`. Not translated from upstream.
// On 64-bit the `None` path (size above usize::MAX) is unreachable, so the tests pin the guard function as far as
// it is reachable and the unchanged load of a normal blocklist.
use crate::blocklist::{bin_size_to_usize, Blocklists__Blocklist};
use crate::net::tr_address;
use std::os::unix::ffi::OsStrExt;

#[test]
fn port01c_bin_size_conversion_is_checked() {
    assert_eq!(bin_size_to_usize(0), Some(0));
    assert_eq!(bin_size_to_usize(4), Some(4));
    assert_eq!(
        bin_size_to_usize(5 * 1024 * 1024 * 1024),
        usize::try_from(5_u64 * 1024 * 1024 * 1024).ok()
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(bin_size_to_usize(u64::MAX), Some(usize::MAX));
    #[cfg(not(target_pointer_width = "64"))]
    assert_eq!(bin_size_to_usize(u64::MAX), None);
}

#[test]
fn port01c_normal_blocklist_loads_unchanged() {
    let dir = std::env::temp_dir().join(format!("port01c-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let ext = dir.join("list.txt");
    let bin = dir.join("list.bin");
    std::fs::write(
        &ext,
        "Austin Law Firm:216.16.1.144-216.16.1.151\nEvil:216.88.88.0-216.88.88.255\n",
    )
    .unwrap();
    let saved = Blocklists__Blocklist::saveNew(
        ext.as_os_str().as_bytes(),
        bin.as_os_str().as_bytes(),
        true,
    );
    assert!(saved.is_some());
    let blocklist = Blocklists__Blocklist::new__2(bin.as_os_str().as_bytes(), true);
    assert!(blocklist.contains(&tr_address::from_string(b"216.16.1.150").unwrap()));
    assert!(blocklist.contains(&tr_address::from_string(b"216.88.88.1").unwrap()));
    assert!(!blocklist.contains(&tr_address::from_string(b"1.2.3.4").unwrap()));
    assert_eq!(2, blocklist.size());
    // a bin file shorter than the prefix is unsupported and rebuilt from the source file
    std::fs::write(&bin, b"x").unwrap();
    let rebuilt = Blocklists__Blocklist::new__2(bin.as_os_str().as_bytes(), true);
    assert!(rebuilt.contains(&tr_address::from_string(b"216.88.88.1").unwrap()));
    assert_eq!(2, rebuilt.size());
    std::fs::remove_dir_all(&dir).unwrap();
}

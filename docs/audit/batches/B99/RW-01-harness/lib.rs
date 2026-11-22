// RW-01 isolation harness (worker 99-6; evidence copy of target/rw01-harness, not part of the build): compiles the real
// crates/libtransmission/src/tr_strbuf.rs and tests/strbuf_test.rs with minimal stand-ins for the
// crate items they use, so the strbuf tests and the mutation runs work while the call sites
// (part 2) still use the old API. Stand-ins: gtest macros (fatal asserts), sv!, shim::B (lossy
// Display), shim::{CStrTemp, c_str, HasCStr} (copied), file::tr_sys_path_dirname (copied).
#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals, dead_code, unused)]

macro_rules! sv {
    ($s:expr) => {
        $s.as_bytes()
    };
}
macro_rules! EXPECT_EQ {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => { assert_eq!($a, $b $(, "{}", $($m),+)?) };
}
macro_rules! EXPECT_NE {
    ($a:expr, $b:expr $(; $($m:expr),+ $(,)?)?) => { assert_ne!($a, $b $(, "{}", $($m),+)?) };
}
macro_rules! EXPECT_TRUE {
    ($a:expr) => { assert!($a) };
}
macro_rules! EXPECT_FALSE {
    ($a:expr) => { assert!(!$a) };
}
macro_rules! TEST {
    ($suite:ident, $name:ident, $body:block) => {
        paste::paste! {
            #[test]
            fn [<$suite _ $name>]() $body
        }
    };
}
macro_rules! TEST_F {
    ($fixture:ident, $name:ident, |$this:ident| $body:block) => {
        paste::paste! {
            #[test]
            fn [<$fixture _ $name>]() {
                let $this = $fixture::default();
                $body
            }
        }
    };
}

pub mod shim {
    use std::fmt;
    use std::os::raw::c_char;
    pub struct B<'a>(pub &'a [u8]);
    impl fmt::Display for B<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.pad(&String::from_utf8_lossy(self.0))
        }
    }
    pub struct CStrTemp(Vec<u8>);
    impl CStrTemp {
        pub fn as_ptr(&self) -> *const c_char {
            self.0.as_ptr() as *const c_char
        }
        pub fn to_bytes(&self) -> &[u8] {
            &self.0[..self.0.len() - 1]
        }
    }
    pub fn c_str(s: &[u8]) -> CStrTemp {
        let mut v = Vec::with_capacity(s.len() + 1);
        v.extend_from_slice(s);
        v.push(0);
        CStrTemp(v)
    }
    pub trait HasCStr {
        fn c_str(&self) -> CStrTemp;
    }
}

pub mod file {
    // copied from crates/libtransmission/src/file_posix.rs (d88ae31f)
    pub fn tr_sys_path_dirname(path: &[u8]) -> &[u8] {
        let len: usize = path.len();
        if len == 0 {
            return sv!(".");
        }
        let has_root: bool = path[0] == b'/';
        let mut end: usize = usize::MAX;
        let mut matched_slash: bool = true;
        {
            let mut i: usize = len.wrapping_sub(1);
            while i >= 1 {
                if path[i] == b'/' {
                    if !matched_slash {
                        end = i;
                        break;
                    }
                } else {
                    matched_slash = false;
                }
                i = i.wrapping_sub(1);
            }
        }
        if end == usize::MAX {
            return if has_root { sv!("/") } else { sv!(".") };
        }
        if has_root && end == 1 {
            return sv!("//");
        }
        return &path[0..std::cmp::min(end, path.len())];
    }
}

#[path = "/w/crates/libtransmission/src/tr_strbuf.rs"]
pub mod tr_strbuf;
pub use crate::tr_strbuf::*;

#[cfg(test)]
pub mod tests {
    pub mod test_fixtures {
        #[derive(Default)]
        pub struct TransmissionTest;
    }
    #[path = "/w/crates/libtransmission/src/tests/strbuf_test.rs"]
    pub mod strbuf_test;
}

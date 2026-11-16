//! Static and global state (RULEBOOK R4.17, section 11).

use std::cell::UnsafeCell;
use std::sync::OnceLock;

/// Remaining users (peer_mgr, rpcimpl; P6 U15 deferred): every other former user is on std atomics, `LazyLock`, `OnceLock` or a leaf `Mutex`.
/// A lazily initialised global with unsynchronised mutable access, the discipline of C++
/// namespace-scope and function-local statics (guarded by a mutex or a single thread by the
/// caller). Initialisation itself is thread-safe and happens once on first access.
pub struct UnsafeGlobal<T> {
    cell: OnceLock<UnsafeCell<T>>,
    init: fn() -> T,
}

// SAFETY: access discipline is the caller's, as for the C++ global this stands for.
unsafe impl<T> Sync for UnsafeGlobal<T> {}
// SAFETY: as above.
unsafe impl<T> Send for UnsafeGlobal<T> {}

impl<T> UnsafeGlobal<T> {
    pub const fn new(init: fn() -> T) -> Self {
        UnsafeGlobal {
            cell: OnceLock::new(),
            init,
        }
    }

    /// # Safety
    /// The caller upholds the exclusion upstream relies on (mutex / single thread) for as
    /// long as the returned reference lives.
    #[allow(clippy::mut_from_ref)]
    pub unsafe fn get(&self) -> &mut T {
        let c = self.cell.get_or_init(|| UnsafeCell::new((self.init)()));
        // SAFETY: forwarded to the caller.
        &mut *c.get()
    }
}

#[cfg(test)]
mod tests {
    use super::UnsafeGlobal;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static INITS: AtomicUsize = AtomicUsize::new(0);
    static V: UnsafeGlobal<Vec<i32>> = UnsafeGlobal::new(|| {
        INITS.fetch_add(1, Ordering::SeqCst);
        vec![1]
    });

    #[test]
    fn lazy_once_and_mutable() {
        assert_eq!(INITS.load(Ordering::SeqCst), 0);
        // SAFETY: single test thread uses V.
        unsafe {
            V.get().push(2);
            assert_eq!(V.get().as_slice(), &[1, 2]);
        }
        assert_eq!(INITS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn non_sync_payload_in_static() {
        static R: UnsafeGlobal<std::rc::Rc<i32>> = UnsafeGlobal::new(|| std::rc::Rc::new(7));
        // SAFETY: single thread.
        assert_eq!(unsafe { **R.get() }, 7);
    }
}

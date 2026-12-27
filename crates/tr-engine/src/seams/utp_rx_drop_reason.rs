#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum UtpRxDropReason {
    Window = 0,
    Reorder = 1,
    Space = 2,
}

impl UtpRxDropReason {
    pub const fn index(self) -> usize {
        self as usize
    }
}

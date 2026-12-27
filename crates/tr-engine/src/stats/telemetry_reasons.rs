//! Closed reason sets; each discriminant is a telemetry array index.

/// Who supplied a failed piece; the discriminant indexes the `*_by_source` arrays.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum CorruptSource {
    Peer = 0,
    Webseed = 1,
    /// Several sources, or one that is no longer known.
    Mixed = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum DisconnectReason {
    IdleTimeout = 0,
    RemoteEof = 1,
    IoError = 2,
    ProtocolError = 3,
    ChokeOrLimit = 4,
    Banned = 5,
    Duplicate = 6,
    StopOrShutdown = 7,
}

impl DisconnectReason {
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum HandshakeFailReason {
    Eof = 0,
    Timeout = 1,
    Protocol = 2,
    IoOther = 3,
}

impl HandshakeFailReason {
    pub const fn index(self) -> usize {
        self as usize
    }
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum RedialReason {
    Fresh = 0,
    ShortSessionBackoff = 1,
    DialRetry = 2,
    RedundantSeedRetry = 3,
}

impl RedialReason {
    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum PreAdmissionRejectReason {
    DuplicateIp = 0,
    PendingDialRace = 1,
    LimitRefusal = 2,
    BannedOrBlocked = 3,
    UnavailableTorrent = 4,
}

impl PreAdmissionRejectReason {
    pub const fn index(self) -> usize {
        self as usize
    }
}

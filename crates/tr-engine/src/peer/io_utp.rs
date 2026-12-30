//! uTP stream adapter with bounded retry on a full command queue.

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use bytes::{Bytes, BytesMut};
use tokio::io::{AsyncReadExt as _, ReadBuf};
use tokio::sync::mpsc::error::TrySendError;
use tokio::time::Sleep;

use super::{IO_CHUNK, PeerTransport, READ_LOW_WATER, READ_SLAB, Transport, poll_tcp_burst};
use crate::peer::utp::{UtpCommand, UtpStream};

const UTP_RETRY: Duration = Duration::from_millis(5);

#[derive(Default)]
pub(super) struct Retry(Option<Pin<Box<Sleep>>>);

impl Retry {
    fn waiting(&mut self, cx: &mut Context<'_>) -> bool {
        let busy = self
            .0
            .as_mut()
            .is_some_and(|d| d.as_mut().poll(cx).is_pending());
        if !busy {
            self.0 = None;
        }
        busy
    }

    pub(super) fn poll_result(
        &mut self,
        cx: &mut Context<'_>,
        result: Result<(), TrySendError<UtpCommand>>,
    ) -> Poll<io::Result<()>> {
        match result {
            Ok(()) => Poll::Ready(Ok(())),
            Err(TrySendError::Closed(_)) => Poll::Ready(Err(io::ErrorKind::BrokenPipe.into())),
            Err(TrySendError::Full(_)) => {
                let delay = self
                    .0
                    .get_or_insert_with(|| Box::pin(tokio::time::sleep(UTP_RETRY)));
                if delay.as_mut().poll(cx).is_ready() {
                    self.0 = None;
                    cx.waker().wake_by_ref();
                }
                Poll::Pending
            }
        }
    }
}

const UTP_DRAIN_MIN_CHUNKS: usize = 24;
const UTP_DRAIN_MIN_BYTES: usize = 32 * 1024;
const UTP_DRAIN_PRESSURE_CHUNKS: usize = 32;

pub(super) struct UtpIo {
    pub(super) stream: UtpStream,
    chunk: Bytes,
    chunk_len: usize,
    drained_chunks: usize,
    drained_bytes: usize,
    drain_urgent: bool,
    drain_retry: Retry,
    pub(super) write_retry: Retry,
}

impl UtpIo {
    pub(super) fn new(stream: UtpStream) -> Self {
        Self {
            stream,
            chunk: Bytes::new(),
            chunk_len: 0,
            drained_chunks: 0,
            drained_bytes: 0,
            drain_urgent: false,
            drain_retry: Retry::default(),
            write_retry: Retry::default(),
        }
    }

    fn note_chunk_finished(&mut self) {
        self.drained_chunks = self.drained_chunks.saturating_add(1);
        self.drained_bytes = self.drained_bytes.saturating_add(self.chunk_len);
        self.chunk_len = 0;
    }

    fn should_notify_drained(&self) -> bool {
        self.drain_urgent
            || self.drained_chunks >= UTP_DRAIN_MIN_CHUNKS
            || self.drained_bytes >= UTP_DRAIN_MIN_BYTES
            || (self.drained_chunks != 0 && self.stream.rx_len() >= UTP_DRAIN_PRESSURE_CHUNKS)
    }

    pub(super) fn poll_drained(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if !self.should_notify_drained() {
            return Poll::Ready(Ok(()));
        }
        if self.drain_retry.waiting(cx) {
            return Poll::Pending;
        }
        let result = self.drain_retry.poll_result(cx, self.stream.read_drained());
        if matches!(result, Poll::Ready(Ok(()))) {
            (self.drained_chunks, self.drained_bytes, self.drain_urgent) = (0, 0, false);
        }
        result
    }

    pub(super) fn poll_read(
        &mut self,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        std::task::ready!(self.poll_drained(cx))?;
        if self.chunk.is_empty() {
            let next = std::pin::pin!(self.stream.recv());
            let Some(chunk) = std::task::ready!(next.poll(cx)) else {
                return Poll::Ready(Ok(()));
            };
            self.chunk_len = chunk.len();
            self.chunk = chunk;
        }
        loop {
            let len = self.chunk.len().min(buf.remaining());
            buf.put_slice(&self.chunk.split_to(len));
            let chunk_finished = self.chunk.is_empty();
            if chunk_finished {
                self.note_chunk_finished();
            }
            if !chunk_finished || buf.remaining() == 0 {
                break;
            }
            // Burst-drain already-queued chunks; one ReadDrained acks them all.
            let Ok(next) = self.stream.try_recv() else {
                break;
            };
            self.chunk_len = next.len();
            self.chunk = next;
        }
        Poll::Ready(Ok(()))
    }

    /// Copying path for plain `AsyncWrite` callers (handshakes).
    pub(super) fn poll_write(
        &mut self,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        let part = bytes.get(..bytes.len().min(IO_CHUNK)).unwrap_or_default();
        self.poll_write_bytes_inner(cx, Bytes::copy_from_slice(part))
    }

    /// Zero-copy path: slices the shared buffer.
    pub(super) fn poll_write_bytes(
        &mut self,
        cx: &mut Context<'_>,
        bytes: &Bytes,
    ) -> Poll<io::Result<usize>> {
        self.poll_write_bytes_inner(cx, bytes.slice(..bytes.len().min(IO_CHUNK)))
    }

    /// Awaits incoming uTP bytes before allocating `buf`, then drains any queued burst.
    pub(super) fn poll_burst(
        &mut self,
        cx: &mut Context<'_>,
        limit: usize,
        buf: &mut BytesMut,
        framed: bool,
    ) -> Poll<io::Result<bool>> {
        if limit == 0 {
            return Poll::Pending;
        }
        while self.chunk.is_empty() {
            std::task::ready!(self.poll_drained(cx))?;
            let next = std::pin::pin!(self.stream.recv());
            let Some(chunk) = std::task::ready!(next.poll(cx)) else {
                return Poll::Ready(Ok(false));
            };
            if chunk.is_empty() {
                self.drained_chunks = self.drained_chunks.saturating_add(1);
                continue;
            }
            self.chunk_len = chunk.len();
            self.chunk = chunk;
        }
        let before = buf.len();
        let mut rem = limit;
        while rem > 0 {
            let take = self.chunk.len().min(rem);
            let next = if take == self.chunk.len() && rem > take {
                self.stream.try_recv().ok()
            } else {
                None
            };
            if buf.capacity() - buf.len() < take {
                let want = if next.as_ref().is_some_and(|c| !c.is_empty()) {
                    if framed {
                        READ_SLAB
                            .saturating_sub(buf.len())
                            .max(READ_LOW_WATER)
                            .max(take)
                    } else {
                        rem
                    }
                } else {
                    take
                };
                buf.reserve(want);
            }
            buf.extend_from_slice(&self.chunk.split_to(take));
            rem -= take;
            let finished = self.chunk.is_empty();
            if finished {
                self.note_chunk_finished();
            }
            if !finished {
                break;
            }
            match next {
                Some(chunk) if !chunk.is_empty() => {
                    self.chunk_len = chunk.len();
                    self.chunk = chunk;
                }
                _ => break,
            }
        }
        // Flush ReadDrained right away if allowance capped a backlog so zero windows reopen.
        if rem == 0
            && (self.drained_chunks != 0 || self.chunk_len > self.chunk.len())
            && (!self.chunk.is_empty() || self.stream.rx_len() != 0)
        {
            self.drain_urgent = true;
        }
        Poll::Ready(Ok(buf.len() > before))
    }

    fn poll_write_bytes_inner(
        &mut self,
        cx: &mut Context<'_>,
        part: Bytes,
    ) -> Poll<io::Result<usize>> {
        if self.write_retry.waiting(cx) {
            return Poll::Pending;
        }
        let len = part.len();
        let write = self.stream.try_write(part);
        self.write_retry.poll_result(cx, write).map_ok(|()| len)
    }
}

impl PeerTransport {
    pub(in crate::peer::io) const fn is_utp(&self) -> bool {
        matches!(self.0, Transport::Utp(_))
    }

    pub(in crate::peer::io) fn poll_read_burst(
        &mut self,
        cx: &mut Context<'_>,
        size: usize,
        read_buf: &mut BytesMut,
        framed: bool,
    ) -> Poll<io::Result<bool>> {
        match &mut self.0 {
            Transport::Tcp(stream) => poll_tcp_burst(stream, cx, size, read_buf, framed),
            Transport::Utp(utp) => utp.poll_burst(cx, size, read_buf, framed),
            Transport::Proxy(_) => {
                if read_buf.capacity() - read_buf.len() < size {
                    read_buf.reserve(size);
                }
                let mut reader = (&mut *self).take(size as u64);
                let n = std::task::ready!(std::pin::pin!(reader.read_buf(read_buf)).poll(cx))?;
                Poll::Ready(Ok(n != 0))
            }
        }
    }
}

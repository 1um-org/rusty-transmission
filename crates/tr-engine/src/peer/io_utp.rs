//! uTP stream adapter with bounded retry on a full command queue.

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use bytes::Bytes;
use tokio::io::ReadBuf;
use tokio::sync::mpsc::error::TrySendError;
use tokio::time::Sleep;

use super::IO_CHUNK;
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

pub(super) struct UtpIo {
    pub(super) stream: UtpStream,
    chunk: Bytes,
    drained: bool,
    drain_retry: Retry,
    pub(super) write_retry: Retry,
}

impl UtpIo {
    pub(super) fn new(stream: UtpStream) -> Self {
        Self {
            stream,
            chunk: Bytes::new(),
            drained: false,
            drain_retry: Retry::default(),
            write_retry: Retry::default(),
        }
    }

    pub(super) fn poll_drained(&mut self, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        if !self.drained {
            return Poll::Ready(Ok(()));
        }
        if self.drain_retry.waiting(cx) {
            return Poll::Pending;
        }
        let result = self.drain_retry.poll_result(cx, self.stream.read_drained());
        if matches!(result, Poll::Ready(Ok(()))) {
            self.drained = false;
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
            self.chunk = chunk;
        }
        loop {
            let len = self.chunk.len().min(buf.remaining());
            buf.put_slice(&self.chunk.split_to(len));
            let chunk_finished = self.chunk.is_empty();
            self.drained |= chunk_finished;
            if !chunk_finished || buf.remaining() == 0 {
                break;
            }
            // Burst-drain already-queued chunks; one ReadDrained acks them all.
            let Ok(next) = self.stream.try_recv() else {
                break;
            };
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

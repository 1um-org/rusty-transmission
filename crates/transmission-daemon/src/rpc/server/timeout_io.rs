//! I/O wrapper that fails a connection whose peer stops draining writes.
//!
//! Two deadlines guard writes: an idle deadline that resets on every byte of
//! progress, and an absolute response deadline that starts when a write first
//! stalls and is only cleared when a flush or shutdown completes. The second
//! one stops a slow-drain peer (e.g. 1 byte every 14s) from holding a slot.

use std::future::Future as _;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::time::{Sleep, sleep};

pub(super) const WRITE_DEADLINE: Duration = Duration::from_secs(15);
pub(super) const MAX_RESPONSE_DEADLINE: Duration = Duration::from_secs(120);

pub(super) struct TimeoutIo<Io> {
    inner: Io,
    idle: Duration,
    absolute: Duration,
    deadline: Option<Pin<Box<Sleep>>>,
    response_deadline: Option<Pin<Box<Sleep>>>,
}

impl<Io> TimeoutIo<Io> {
    pub(super) fn new(inner: Io) -> Self {
        Self::with_limits(inner, WRITE_DEADLINE, MAX_RESPONSE_DEADLINE)
    }

    fn with_limits(inner: Io, idle: Duration, absolute: Duration) -> Self {
        Self {
            inner,
            idle,
            absolute,
            deadline: None,
            response_deadline: None,
        }
    }

    /// `completes` is true for flush/shutdown: a finished flush ends the response
    /// and clears the absolute deadline; a plain write making progress does not.
    fn guard<T>(
        &mut self,
        cx: &mut Context<'_>,
        poll: Poll<io::Result<T>>,
        completes: bool,
    ) -> Poll<io::Result<T>> {
        if poll.is_ready() {
            self.deadline = None;
            if completes {
                self.response_deadline = None;
            }
            return poll;
        }
        let idle_fired = expired(&mut self.deadline, cx, self.idle);
        let absolute_fired = expired(&mut self.response_deadline, cx, self.absolute);
        if idle_fired || absolute_fired {
            self.deadline = None;
            self.response_deadline = None;
            return Poll::Ready(Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "RPC write timed out",
            )));
        }
        Poll::Pending
    }
}

/// Arms `slot` on first use and reports whether it has fired (polling registers the waker).
fn expired(slot: &mut Option<Pin<Box<Sleep>>>, cx: &mut Context<'_>, after: Duration) -> bool {
    slot.get_or_insert_with(|| Box::pin(sleep(after)))
        .as_mut()
        .poll(cx)
        .is_ready()
}

impl<Io: AsyncRead + Unpin> AsyncRead for TimeoutIo<Io> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        Pin::new(&mut self.inner).poll_read(cx, buf)
    }
}

impl<Io: AsyncWrite + Unpin> AsyncWrite for TimeoutIo<Io> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        data: &[u8],
    ) -> Poll<io::Result<usize>> {
        let poll = Pin::new(&mut self.inner).poll_write(cx, data);
        self.guard(cx, poll, false)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let poll = Pin::new(&mut self.inner).poll_flush(cx);
        self.guard(cx, poll, true)
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        let poll = Pin::new(&mut self.inner).poll_shutdown(cx);
        self.guard(cx, poll, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt as _;

    /// Accepts one byte per `gap`, like a peer draining very slowly.
    struct Trickle {
        gap: Duration,
        wait: Option<Pin<Box<Sleep>>>,
    }

    impl AsyncWrite for Trickle {
        fn poll_write(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            data: &[u8],
        ) -> Poll<io::Result<usize>> {
            let gap = self.gap;
            let wait = self.wait.get_or_insert_with(|| Box::pin(sleep(gap)));
            if wait.as_mut().poll(cx).is_pending() {
                return Poll::Pending;
            }
            self.wait = None;
            Poll::Ready(Ok(data.len().min(1)))
        }

        fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }

        fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

    fn trickle(gap_ms: u64) -> Trickle {
        Trickle {
            gap: Duration::from_millis(gap_ms),
            wait: None,
        }
    }

    #[tokio::test]
    async fn slow_drain_hits_absolute_cap_before_idle() {
        // Each byte arrives within 10ms, so the 50ms idle deadline never fires;
        // the 60ms absolute deadline does, well before 100 bytes (~1s) are drained.
        let mut io = TimeoutIo::with_limits(
            trickle(10),
            Duration::from_millis(50),
            Duration::from_millis(60),
        );
        let result = io.write_all(&[0u8; 100]).await;
        assert!(matches!(&result, Err(e) if e.kind() == io::ErrorKind::TimedOut));
    }

    #[tokio::test]
    async fn prompt_drain_completes_within_limits() {
        let mut io = TimeoutIo::with_limits(
            trickle(10),
            Duration::from_millis(50),
            Duration::from_secs(1),
        );
        let result = io.write_all(&[0u8; 3]).await;
        assert!(result.is_ok());
    }
}

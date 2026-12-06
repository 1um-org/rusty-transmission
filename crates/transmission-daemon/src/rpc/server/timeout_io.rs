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

    fn is_write_vectored(&self) -> bool {
        self.inner.is_write_vectored()
    }

    fn poll_write_vectored(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bufs: &[io::IoSlice<'_>],
    ) -> Poll<io::Result<usize>> {
        let poll = Pin::new(&mut self.inner).poll_write_vectored(cx, bufs);
        self.guard(cx, poll, false)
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

    struct VectoredTrickle {
        gap: Duration,
        chunk: usize,
        wait: Option<Pin<Box<Sleep>>>,
        vectored_calls: usize,
        scalar_calls: usize,
    }

    impl AsyncWrite for VectoredTrickle {
        fn poll_write(
            mut self: Pin<&mut Self>,
            _cx: &mut Context<'_>,
            data: &[u8],
        ) -> Poll<io::Result<usize>> {
            self.scalar_calls += 1;
            Poll::Ready(Ok(data.len().min(1)))
        }

        fn poll_write_vectored(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
            bufs: &[io::IoSlice<'_>],
        ) -> Poll<io::Result<usize>> {
            self.vectored_calls += 1;
            let gap = self.gap;
            if !gap.is_zero() {
                let wait = self.wait.get_or_insert_with(|| Box::pin(sleep(gap)));
                if wait.as_mut().poll(cx).is_pending() {
                    return Poll::Pending;
                }
                self.wait = None;
            }
            let total: usize = bufs.iter().map(|b| b.len()).sum();
            Poll::Ready(Ok(total.min(self.chunk)))
        }

        fn is_write_vectored(&self) -> bool {
            true
        }

        fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }

        fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            Poll::Ready(Ok(()))
        }
    }

    fn vectored_trickle(gap_ms: u64, chunk: usize) -> VectoredTrickle {
        VectoredTrickle {
            gap: Duration::from_millis(gap_ms),
            chunk,
            wait: None,
            vectored_calls: 0,
            scalar_calls: 0,
        }
    }

    #[tokio::test]
    async fn vectored_writes_forward_flag_and_enforce_deadlines() {
        assert!(!TimeoutIo::new(trickle(10)).is_write_vectored());

        let mut io = TimeoutIo::with_limits(
            vectored_trickle(1, 8),
            Duration::from_millis(50),
            Duration::from_secs(1),
        );
        assert!(io.is_write_vectored());
        let wrapped = hyper_util::rt::TokioIo::new(TimeoutIo::new(vectored_trickle(0, 8)));
        assert!(hyper::rt::Write::is_write_vectored(&wrapped));

        let slices = [io::IoSlice::new(b"ab"), io::IoSlice::new(b"cd")];
        let written = io.write_vectored(&slices).await;
        assert!(matches!(written, Ok(4)));
        assert!(io.inner.vectored_calls > 0);
        assert_eq!(io.inner.scalar_calls, 0);

        // Idle timeout fires on stalled vectored write.
        let mut idle_io = TimeoutIo::with_limits(
            vectored_trickle(200, 1),
            Duration::from_millis(25),
            Duration::from_secs(1),
        );
        let idle_res = idle_io.write_vectored(&slices).await;
        assert!(matches!(&idle_res, Err(e) if e.kind() == io::ErrorKind::TimedOut));

        // Absolute response deadline fires on slow-draining vectored writes.
        let mut slow_io = TimeoutIo::with_limits(
            vectored_trickle(10, 1),
            Duration::from_millis(50),
            Duration::from_millis(60),
        );
        let mut timed_out = false;
        for _ in 0..100 {
            if let Err(err) = slow_io.write_vectored(&slices).await {
                assert_eq!(err.kind(), io::ErrorKind::TimedOut);
                timed_out = true;
                break;
            }
        }
        assert!(timed_out);
    }
}

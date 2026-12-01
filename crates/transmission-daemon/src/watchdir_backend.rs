//! Watch-directory timing and Linux event readiness.

use std::os::fd::OwnedFd;
use std::time::Duration;

use tokio::time::{Instant, Interval, MissedTickBehavior, interval_at};

const POLL_INTERVAL: Duration = Duration::from_millis(1_000);

pub(super) enum Backend {
    Poll(Interval),
    #[cfg(target_os = "linux")]
    Inotify {
        notifications: linux::Notifications,
        retry_at: Option<Instant>,
    },
}

impl Backend {
    pub(super) fn new(dir: &OwnedFd, force_generic: bool) -> Self {
        #[cfg(target_os = "linux")]
        if !force_generic {
            match linux::open(dir) {
                Ok(notifications) => {
                    return Self::Inotify {
                        notifications,
                        retry_at: None,
                    };
                }
                Err(error) => log::warn!("Watchdir notifications unavailable, polling: {error}"),
            }
        }
        let _ = (dir, force_generic);
        Self::Poll(poller())
    }

    pub(super) async fn wait(&mut self, retry: bool) {
        match self {
            Self::Poll(interval) => {
                interval.tick().await;
            }
            #[cfg(target_os = "linux")]
            Self::Inotify {
                notifications,
                retry_at,
            } => {
                let result = if retry {
                    let deadline = *retry_at.get_or_insert_with(|| Instant::now() + POLL_INTERVAL);
                    tokio::select! {
                        result = linux::wait(notifications) => result,
                        _ = tokio::time::sleep_until(deadline) => Ok(()),
                    }
                } else {
                    linux::wait(notifications).await
                };
                *retry_at = None;
                if let Err(error) = result {
                    log::warn!("Watchdir notifications stopped, polling: {error}");
                    *self = Self::Poll(poller());
                }
            }
        }
        let _ = retry;
    }
}

fn poller() -> Interval {
    let mut interval = interval_at(Instant::now() + POLL_INTERVAL, POLL_INTERVAL);
    interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
    interval
}

#[cfg(target_os = "linux")]
mod linux {
    use std::io;
    use std::os::fd::{AsFd, AsRawFd, OwnedFd, RawFd};
    use std::path::Path;

    use nix::sys::inotify::{AddWatchFlags, InitFlags, Inotify};
    use tokio::io::unix::AsyncFd;

    pub(in crate::watchdir) type Notifications = AsyncFd<InotifyFd>;

    pub(in crate::watchdir) struct InotifyFd(Inotify);

    impl AsRawFd for InotifyFd {
        fn as_raw_fd(&self) -> RawFd {
            self.0.as_fd().as_raw_fd()
        }
    }

    pub(super) fn open(dir: &OwnedFd) -> io::Result<Notifications> {
        let inotify = Inotify::init(InitFlags::IN_NONBLOCK | InitFlags::IN_CLOEXEC)?;
        let anchored = format!("/proc/self/fd/{}", dir.as_raw_fd());
        inotify.add_watch(
            Path::new(&anchored),
            AddWatchFlags::IN_CLOSE_WRITE
                | AddWatchFlags::IN_MOVED_TO
                | AddWatchFlags::IN_CREATE
                | AddWatchFlags::IN_ONLYDIR,
        )?;
        // InotifyFd owns OwnedFd; #![forbid(unsafe_code)] precludes unsafe AsyncFd::register
        #[allow(deprecated)]
        AsyncFd::new(InotifyFd(inotify))
    }

    pub(super) async fn wait(notifications: &Notifications) -> io::Result<()> {
        loop {
            let mut ready = notifications.readable().await?;
            match ready
                .try_io(|notifier| notifier.get_ref().0.read_events().map_err(io::Error::from))
            {
                Ok(Ok(events)) => {
                    if events
                        .iter()
                        .any(|event| event.mask.contains(AddWatchFlags::IN_IGNORED))
                    {
                        return Err(io::Error::other("watch directory is no longer monitored"));
                    }
                    return Ok(());
                }
                Ok(Err(error)) if error.kind() != io::ErrorKind::Interrupted => return Err(error),
                _ => {}
            }
        }
    }
}

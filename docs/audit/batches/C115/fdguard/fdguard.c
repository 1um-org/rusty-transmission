// fdguard: LD_PRELOAD double-close / use-after-close detector (C120 scratch, never merged). Linux container only.
// Build: gcc -shared -fPIC -O1 -g -o fdguard.so fdguard.c -ldl -pthread
// Use:   FDG_LOG=/path/prefix LD_PRELOAD=/path/fdguard.so <program>   (reports go to "$FDG_LOG.<pid>")
//
// close(fd): fd in quarantine -> "SECOND CLOSE" (both backtraces) + abort(); fcntl(F_GETFD) = EBADF -> "EBADF CLOSE" +
// abort(); fds <= 2 are closed for real; otherwise the closer's backtrace is recorded and the description is released
// by dup3(/dev/null fd, fd, O_CLOEXEC), which keeps the number occupied (the kernel cannot reuse it). The number is
// quarantined in a FIFO of 256 (overflow really closes the oldest). dup2/dup3 onto a quarantined newfd un-quarantine it
// first. read/write/send/recv/sendmsg/recvmsg/poll/ppoll/epoll_wait/epoll_pwait/epoll_ctl(ADD,MOD) on a quarantined fd
// -> "USE AFTER CLOSE" + abort(). epoll_ctl(DEL) on a quarantined fd: logged only, returns -1/EBADF (the daemon's event
// loop does DEL after close on purpose).
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <execinfo.h>
#include <fcntl.h>
#include <poll.h>
#include <pthread.h>
#include <signal.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/epoll.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <sys/types.h>
#include <sys/uio.h>
#include <unistd.h>

#define MAXFD 65536
#define BTN 14
#define RING 256

static unsigned char q[MAXFD];       // 1 = quarantined
static unsigned int qseq[MAXFD];     // generation of the quarantine
static void *qbt[MAXFD][BTN];
static int qbtn[MAXFD];
static int ring_fd[RING];
static unsigned int ring_seq[RING];
static int ring_head, ring_count;
static int nullfd = -1;
static pthread_mutex_t mu = PTHREAD_MUTEX_INITIALIZER;
static __thread int busy;

static int (*r_close)(int);
static int (*r_dup2)(int, int);
static int (*r_dup3)(int, int, int);
static ssize_t (*r_read)(int, void *, size_t);
static ssize_t (*r_write)(int, const void *, size_t);
static ssize_t (*r_send)(int, const void *, size_t, int);
static ssize_t (*r_recv)(int, void *, size_t, int);
static ssize_t (*r_sendto)(int, const void *, size_t, int, const struct sockaddr *, socklen_t);
static ssize_t (*r_recvfrom)(int, void *, size_t, int, struct sockaddr *, socklen_t *);
static ssize_t (*r_sendmsg)(int, const struct msghdr *, int);
static ssize_t (*r_recvmsg)(int, struct msghdr *, int);
static int (*r_poll)(struct pollfd *, nfds_t, int);
static int (*r_ppoll)(struct pollfd *, nfds_t, const struct timespec *, const sigset_t *);
static int (*r_epoll_wait)(int, struct epoll_event *, int, int);
static int (*r_epoll_pwait)(int, struct epoll_event *, int, int, const sigset_t *);
static int (*r_epoll_ctl)(int, int, int, struct epoll_event *);

#define RES(var, name) do { if (!(var)) var = dlsym(RTLD_NEXT, name); } while (0)

static void sys_close(int fd) { syscall(SYS_close, fd); }

static void logw(const char *s, size_t n) {
  char path[512];
  const char *p = getenv("FDG_LOG");
  if (!p) p = "/tmp/fdguard";
  snprintf(path, sizeof path, "%s.%d", p, (int)syscall(SYS_getpid));
  int fd = (int)syscall(SYS_openat, AT_FDCWD, path, O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0644);
  if (fd < 0) return;
  syscall(SYS_write, fd, s, n);
  sys_close(fd);
}
static void logs(const char *s) { logw(s, strlen(s)); }

static void log_bt(const char *title, void *const *bt, int n) {
  char path[512];
  const char *p = getenv("FDG_LOG");
  if (!p) p = "/tmp/fdguard";
  logs(title);
  snprintf(path, sizeof path, "%s.%d", p, (int)syscall(SYS_getpid));
  int fd = (int)syscall(SYS_openat, AT_FDCWD, path, O_WRONLY | O_CREAT | O_APPEND | O_CLOEXEC, 0644);
  if (fd < 0) return;
  backtrace_symbols_fd((void *const *)bt, n, fd);
  sys_close(fd);
}

static void append_maps(void) {
  int fd = (int)syscall(SYS_openat, AT_FDCWD, "/proc/self/maps", O_RDONLY | O_CLOEXEC, 0);
  if (fd < 0) return;
  logs("--- /proc/self/maps ---\n");
  char buf[4096];
  ssize_t n;
  while ((n = syscall(SYS_read, fd, buf, sizeof buf)) > 0) logw(buf, (size_t)n);
  sys_close(fd);
}

static void fatal(const char *kind, int fd, const char *fn, void *const *bt, int n, int has_first) {
  char head[256];
  snprintf(head, sizeof head, "FDGUARD %s fd=%d in %s tid=%ld\n--- this call ---\n", kind, fd, fn, (long)syscall(SYS_gettid));
  log_bt(head, bt, n);
  if (has_first && fd >= 0 && fd < MAXFD) log_bt("--- earlier close of the same fd ---\n", qbt[fd], qbtn[fd]);
  append_maps();
  abort();
}

static inline int isq(int fd) { return fd >= 3 && fd < MAXFD && *(volatile unsigned char *)&q[fd]; }

static void check_use(int fd, const char *fn) {
  if (isq(fd)) {
    void *bt[BTN];
    int n = backtrace(bt, BTN);
    fatal("USE AFTER CLOSE", fd, fn, bt, n, 1);
  }
}

static void unquarantine(int fd) {
  if (fd >= 3 && fd < MAXFD && q[fd]) {
    pthread_mutex_lock(&mu);
    q[fd] = 0;
    pthread_mutex_unlock(&mu);
  }
}

int close(int fd) {
  RES(r_close, "close");
  if (busy || fd <= 2 || fd >= MAXFD || fd == nullfd) return r_close(fd);
  busy = 1;
  void *bt[BTN];
  int n = backtrace(bt, BTN);
  if (q[fd]) fatal("SECOND CLOSE", fd, "close", bt, n, 1);
  RES(r_dup3, "dup3");
  if (fcntl(fd, F_GETFD) == -1 && errno == EBADF) fatal("EBADF CLOSE", fd, "close", bt, n, 0);
  char link[64], target[256];
  snprintf(link, sizeof link, "/proc/self/fd/%d", fd);
  ssize_t tl = readlink(link, target, sizeof target - 1);
  if (tl > 0) {
    target[tl] = 0;
    if (tl >= 10 && strcmp(target + tl - 10, "/conf/lock") == 0) {
      char head[400];
      snprintf(head, sizeof head, "LOCK CLOSE fd=%d -> %s tid=%ld\n", fd, target, (long)syscall(SYS_gettid));
      log_bt(head, bt, n);
    }
  }
  pthread_mutex_lock(&mu);
  int old_to_close = -1;
  if (ring_count == RING) {
    int ofd = ring_fd[ring_head];
    if (q[ofd] && qseq[ofd] == ring_seq[ring_head]) {
      q[ofd] = 0;
      old_to_close = ofd;
    }
    ring_head = (ring_head + 1) % RING;
    ring_count--;
  }
  int idx = (ring_head + ring_count) % RING;
  static unsigned int seq;
  ++seq;
  ring_fd[idx] = fd;
  ring_seq[idx] = seq;
  ring_count++;
  memcpy(qbt[fd], bt, sizeof bt);
  qbtn[fd] = n;
  qseq[fd] = seq;
  int rc = r_dup3(nullfd, fd, O_CLOEXEC);
  if (rc >= 0) q[fd] = 1;
  pthread_mutex_unlock(&mu);
  if (old_to_close >= 0) {
    // release the number: the slot holds /dev/null, a real close is safe now that it is un-quarantined
    r_close(old_to_close);
  }
  busy = 0;
  if (rc < 0) return r_close(fd);
  return 0;
}

int dup2(int oldfd, int newfd) {
  RES(r_dup2, "dup2");
  unquarantine(newfd);
  return r_dup2(oldfd, newfd);
}
int dup3(int oldfd, int newfd, int flags) {
  RES(r_dup3, "dup3");
  unquarantine(newfd);
  return r_dup3(oldfd, newfd, flags);
}

ssize_t read(int fd, void *b, size_t n) { RES(r_read, "read"); check_use(fd, "read"); return r_read(fd, b, n); }
ssize_t write(int fd, const void *b, size_t n) { RES(r_write, "write"); check_use(fd, "write"); return r_write(fd, b, n); }
ssize_t send(int fd, const void *b, size_t n, int f) { RES(r_send, "send"); check_use(fd, "send"); return r_send(fd, b, n, f); }
ssize_t recv(int fd, void *b, size_t n, int f) { RES(r_recv, "recv"); check_use(fd, "recv"); return r_recv(fd, b, n, f); }
ssize_t sendto(int fd, const void *b, size_t n, int f, const struct sockaddr *a, socklen_t l) { RES(r_sendto, "sendto"); check_use(fd, "sendto"); return r_sendto(fd, b, n, f, a, l); }
ssize_t recvfrom(int fd, void *b, size_t n, int f, struct sockaddr *a, socklen_t *l) { RES(r_recvfrom, "recvfrom"); check_use(fd, "recvfrom"); return r_recvfrom(fd, b, n, f, a, l); }
ssize_t sendmsg(int fd, const struct msghdr *m, int f) { RES(r_sendmsg, "sendmsg"); check_use(fd, "sendmsg"); return r_sendmsg(fd, m, f); }
ssize_t recvmsg(int fd, struct msghdr *m, int f) { RES(r_recvmsg, "recvmsg"); check_use(fd, "recvmsg"); return r_recvmsg(fd, m, f); }

int poll(struct pollfd *p, nfds_t n, int t) {
  RES(r_poll, "poll");
  for (nfds_t i = 0; i < n; i++) check_use(p[i].fd, "poll");
  return r_poll(p, n, t);
}
int ppoll(struct pollfd *p, nfds_t n, const struct timespec *t, const sigset_t *s) {
  RES(r_ppoll, "ppoll");
  for (nfds_t i = 0; i < n; i++) check_use(p[i].fd, "ppoll");
  return r_ppoll(p, n, t, s);
}
int epoll_wait(int e, struct epoll_event *ev, int m, int t) {
  RES(r_epoll_wait, "epoll_wait");
  check_use(e, "epoll_wait");
  return r_epoll_wait(e, ev, m, t);
}
int epoll_pwait(int e, struct epoll_event *ev, int m, int t, const sigset_t *s) {
  RES(r_epoll_pwait, "epoll_pwait");
  check_use(e, "epoll_pwait");
  return r_epoll_pwait(e, ev, m, t, s);
}
int epoll_ctl(int e, int op, int fd, struct epoll_event *ev) {
  RES(r_epoll_ctl, "epoll_ctl");
  check_use(e, "epoll_ctl(epfd)");
  if (isq(fd)) {
    if (op == EPOLL_CTL_DEL) {
      char b[160];
      snprintf(b, sizeof b, "epoll_ctl DEL on quarantined fd=%d (ignored, EBADF)\n", fd);
      logs(b);
      errno = EBADF;
      return -1;
    }
    check_use(fd, "epoll_ctl(fd)");
  }
  return r_epoll_ctl(e, op, fd, ev);
}

static void at_prepare(void) { pthread_mutex_lock(&mu); }
static void at_release(void) { pthread_mutex_unlock(&mu); }

__attribute__((constructor)) static void fdg_init(void) {
  RES(r_close, "close");
  RES(r_dup3, "dup3");
  void *bt[BTN];
  backtrace(bt, BTN); // prime the unwinder (loads libgcc) before any hot use
  int fd = open("/dev/null", O_RDWR | O_CLOEXEC);
  if (fd >= 0) {
    nullfd = fcntl(fd, F_DUPFD_CLOEXEC, 900);
    if (nullfd < 0) nullfd = fd; else r_close(fd);
  }
  pthread_atfork(at_prepare, at_release, at_release);
}

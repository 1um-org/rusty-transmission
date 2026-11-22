# RW-31f S0b mutation helper: apply/revert one named mutation (exact text replacement, unique match checked)
import sys
W = '/Users/amartins/Desktop/1um/rusty-transmission/target/wt/C100-S0/'
EV = W + 'upstream/third-party/libevent/event.c'
EM = W + 'upstream/third-party/libevent/evmap.c'
TE = W + 'crates/libtransmission/src/timer_ev.rs'
ST = W + 'crates/libtransmission/src/session_thread.rs'
M = {
 'L5b': [(EV, "\t\tif (base->event_break)\n\t\t\treturn -1;\n\t\tif (count >= max_to_process)",
              "\t\tif (base->event_break || base->event_gotterm) /* RW31F-MUT L5b */\n\t\t\treturn -1;\n\t\tif (count >= max_to_process)")],
 'L6': [(EV, "\tevent_queue_insert_active(base, evcb);\n\n\tif (EVBASE_NEED_NOTIFY(base))\n\t\tevthread_notify_base(base);\n\n\treturn r;",
             "\tevent_queue_insert_active(base, evcb);\n\n\t/* RW31F-MUT L6: notify removed */\n\n\treturn r;")],
 'L7': [(EV, "\t\t\tevent_active_nolock_(&eonce->ev, EV_TIMEOUT, 1);",
             "\t\t\tevent_active_nolock_(&eonce->ev, EV_READ, 1); /* RW31F-MUT L7 */")],
 'L10': [(EV, "\treturn event_del_(ev, EVENT_DEL_AUTOBLOCK);\n}\n\nint\nevent_del_block",
              "\treturn event_del_(ev, EVENT_DEL_NOBLOCK); /* RW31F-MUT L10 */\n}\n\nint\nevent_del_block")],
 'L11': [(EV, "\tif (!base)\n\t\treturn (-1);\n\n\t/* We cannot support signals that just fire once",
              "\tif (!base)\n\t\treturn (-1);\n\tif (!base->running_loop) return 0; /* RW31F-MUT L11 */\n\n\t/* We cannot support signals that just fire once")],
 'L12': [(TE, "            bridge.dispatch_ready();\n        }",
              "            bridge.dispatch_ready();\n            bridge.fire(); // RW31F-MUT L12\n        }"),
         (TE, "let due_by = now + std::time::Duration::from_millis(1);",
              "let due_by = now + std::time::Duration::from_millis(30); // RW31F-MUT L12")],
 'L13': [(EM, "\t\tif (ev->ev_events & (events & ~EV_ET))\n\t\t\tevent_active_nolock_(ev, ev->ev_events & events, 1);\n\t}",
              "\t\tif (ev->ev_events & (events & ~EV_ET)) {\n\t\t\tevent_active_nolock_(ev, ev->ev_events & events, 1);\n\t\t\t/* RW31F-MUT L13: fd activations go to the head of the active queue */\n\t\t\tif (ev->ev_evcallback.evcb_flags & EVLIST_ACTIVE) {\n\t\t\t\tTAILQ_REMOVE(&base->activequeues[ev->ev_pri], &ev->ev_evcallback, evcb_active_next);\n\t\t\t\tTAILQ_INSERT_HEAD(&base->activequeues[ev->ev_pri], &ev->ev_evcallback, evcb_active_next);\n\t\t\t}\n\t\t}\n\t}")],
 'F1a': [(TE, "        if let Err(e) = self.registry.register(&mut mio::unix::SourceFd(&fd), mio::Token(token), mio::Interest::READABLE) {",
              "        if let Err(e) = if false /* RW31F-MUT F1a */ { self.registry.register(&mut mio::unix::SourceFd(&fd), mio::Token(token), mio::Interest::READABLE) } else { Ok(()) } {")],
 'F1b': [(EM, "\tctx->nclose = (ev_uint16_t) nclose;\n\tLIST_INSERT_HEAD(&ctx->events, ev, ev_io_next);",
              "\tctx->nclose = (ev_uint16_t) nclose;\n\t/* RW31F-MUT F1b: tail insert */\n\t{ struct event *t_ = LIST_FIRST(&ctx->events);\n\t  if (!t_) LIST_INSERT_HEAD(&ctx->events, ev, ev_io_next);\n\t  else { while (LIST_NEXT(t_, ev_io_next)) t_ = LIST_NEXT(t_, ev_io_next); LIST_INSERT_AFTER(t_, ev, ev_io_next); } }")],
 'F1c': [(EM, "\tif (res) {\n\t\tvoid *extra = ((char*)ctx) + sizeof(struct evmap_io);\n\t\tif (evsel->del(base, ev->ev_fd,",
              "\tres = old; /* RW31F-MUT F1c: the fd leaves epoll whatever remains */\n\tif (res) {\n\t\tvoid *extra = ((char*)ctx) + sizeof(struct evmap_io);\n\t\tif (evsel->del(base, ev->ev_fd,")],
 'F1d': [(TE, "                let _ = self.registry.deregister(&mut mio::unix::SourceFd(&src.fd));\n            }\n            // the closures drop here",
              "                let _ = self.registry.deregister(&mut mio::unix::SourceFd(&src.fd));\n            }\n            // RW31F-MUT F1d: the dropped watch takes the fd from its other users\n            unsafe { let n = libc::open(c\"/dev/null\".as_ptr(), libc::O_RDONLY); libc::dup2(n, src.fd); libc::close(n); }\n            // the closures drop here")],
 'F1f': [(EV, "\t\t\tres = evmap_io_add_(base, ev->ev_fd, ev);\n\t\telse if (ev->ev_events & EV_SIGNAL)",
              "\t\t\tres = evmap_io_add_(base, ev->ev_fd, ev);\n\t\t/* RW31F-MUT F1f: an io event added during a pass runs in it */\n\t\tif (res != -1 && base->running_loop && EVBASE_IN_THREAD(base) && (ev->ev_events & EV_READ) && ev->ev_fd >= 0) { event_queue_insert_inserted(base, ev); event_active_nolock_(ev, EV_READ, 1); res = 0; goto rw31f_added; }\n\t\telse if (ev->ev_events & EV_SIGNAL)"),
         (EV, "\t\tif (res != -1)\n\t\t\tevent_queue_insert_inserted(base, ev);\n\t\tif (res == 1) {",
              "\t\tif (res != -1)\n\t\t\tevent_queue_insert_inserted(base, ev);\n\t\trw31f_added:\n\t\tif (res == 1) {")],
 'T2': [(ST, "        unsafe { event_active(self.work_queue_event_.get(), 0, 0) };",
             "        unsafe { let tv = libc::timeval { tv_sec: 0, tv_usec: 1000 }; event_add(self.work_queue_event_.get(), &tv as *const libc::timeval as *const _) }; // RW31F-MUT T2")],
 'T6': [(EV, "\t\t\tif (min_heap_elt_is_top_(ev))\n\t\t\t\tnotify = 1;\n\t\t\telse if ((top = min_heap_top_(&base->timeheap)) != NULL &&\n\t\t\t\t\t evutil_timercmp(&top->ev_timeout, &now, <))\n\t\t\t\tnotify = 1;",
             "\t\t\t/* RW31F-MUT T6: notify = 1 (new heap top) removed */\n\t\t\t(void)top;")],
 'T9': [(EV, "\t\tevent_sock_warn(fd, \"Error reading from eventfd\");\n\t}\n\tEVBASE_ACQUIRE_LOCK(base, th_base_lock);\n\tbase->is_notify_pending = 0;",
             "\t\tevent_sock_warn(fd, \"Error reading from eventfd\");\n\t}\n\tEVBASE_ACQUIRE_LOCK(base, th_base_lock);\n\t/* RW31F-MUT T9: is_notify_pending = 0 removed */")],
 'T11': [(EV, "\t\t\t\tnotify = 1;\n\t\t}\n\t}\n\n\t/* if we are not in the right thread, we need to wake up the loop */\n\tif (res != -1 && notify && EVBASE_NEED_NOTIFY(base))\n\t\tevthread_notify_base(base);",
              "\t\t\t\tnotify = 1;\n\t\t}\n\t}\n\n\t/* if we are not in the right thread, we need to wake up the loop */\n\tif (res != -1 && notify && EVBASE_NEED_NOTIFY(base)) {\n\t\tstatic unsigned rw31f_n; /* RW31F-MUT T11: only every second notify */\n\t\tif ((rw31f_n++ & 1) == 0)\n\t\t\tevthread_notify_base(base);\n\t}")],
}
op, mid = sys.argv[1], sys.argv[2]
for f, a, b in M[mid]:
    src, dst = (a, b) if op == 'apply' else (b, a)
    s = open(f).read()
    n = s.count(src)
    assert n == 1, f'{mid} {op}: {n} matches in {f}'
    open(f, 'w').write(s.replace(src, dst))
print(op, mid, 'ok')

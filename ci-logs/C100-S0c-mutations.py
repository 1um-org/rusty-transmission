# RW-31f S0c mutation helper: apply/revert one named mutation (exact text replacement, unique match checked)
import sys
W = '/Users/amartins/Desktop/1um/rusty-transmission/target/wt/C100-S0/'
EV = W + 'upstream/third-party/libevent/event.c'
EP = W + 'upstream/third-party/libevent/epoll.c'
M = {
 'F1e-W': [(EP, "\tif ((ch->read_change|ch->write_change|ch->close_change) & EV_CHANGE_ET)\n\t\tevents |= EPOLLET;\n",
                "\tif ((ch->read_change|ch->write_change|ch->close_change) & EV_CHANGE_ET)\n\t\tevents |= EPOLLET;\n\tif (events & EPOLLOUT) events |= EPOLLET; /* RW31F-MUT F1e-W: edge-triggered write */\n")],
 'F1e-R': [(EP, "\tif ((ch->read_change|ch->write_change|ch->close_change) & EV_CHANGE_ET)\n\t\tevents |= EPOLLET;\n",
                "\tif ((ch->read_change|ch->write_change|ch->close_change) & EV_CHANGE_ET)\n\t\tevents |= EPOLLET;\n\tif (events & EPOLLIN) events |= EPOLLET; /* RW31F-MUT F1e-R: edge-triggered read registration */\n")],
 'F1g': [(EV, "\t\t\tif (ev->ev_events & EV_PERSIST || ev->ev_flags & EVLIST_FINALIZING)\n\t\t\t\tevent_queue_remove_active(base, evcb);\n\t\t\telse\n\t\t\t\tevent_del_nolock_(ev, EVENT_DEL_NOBLOCK);",
              "\t\t\tif (1 /* RW31F-MUT F1g: one-shots only leave the active queue */ || ev->ev_events & EV_PERSIST || ev->ev_flags & EVLIST_FINALIZING)\n\t\t\t\tevent_queue_remove_active(base, evcb);\n\t\t\telse\n\t\t\t\tevent_del_nolock_(ev, EVENT_DEL_NOBLOCK);")],
 'F1h': [(EV, "\tif (ev->ev_flags & EVLIST_ACTIVE)\n\t\tevent_queue_remove_active(base, event_to_event_callback(ev));\n\telse if (ev->ev_flags & EVLIST_ACTIVE_LATER)\n\t\tevent_queue_remove_active_later(base, event_to_event_callback(ev));\n\n\tif (ev->ev_flags & EVLIST_INSERTED) {\n\t\tevent_queue_remove_inserted(base, ev);",
              "\tif ((ev->ev_flags & EVLIST_ACTIVE) && !((ev->ev_events & EV_PERSIST) && ev->ev_fd >= 0)) /* RW31F-MUT F1h: event_del leaves a persistent fd event on the active queue */\n\t\tevent_queue_remove_active(base, event_to_event_callback(ev));\n\telse if (ev->ev_flags & EVLIST_ACTIVE_LATER)\n\t\tevent_queue_remove_active_later(base, event_to_event_callback(ev));\n\n\tif (ev->ev_flags & EVLIST_INSERTED) {\n\t\tevent_queue_remove_inserted(base, ev);")],
 'L5r3': [(EV, "\t\t\t * it fast (and order-preserving). */\n\t\t\tactivate = 1;\n",
               "\t\t\t * it fast (and order-preserving). */\n\t\t\t/* RW31F-MUT L5r3: event.c:2076-2081 activate branch removed */\n")],
}
op, mid = sys.argv[1], sys.argv[2]
for f, a, b in M[mid]:
    src, dst = (a, b) if op == 'apply' else (b, a)
    s = open(f).read()
    n = s.count(src)
    assert n == 1, f'{mid} {op}: {n} matches in {f}'
    open(f, 'w').write(s.replace(src, dst))
print(op, mid, 'ok')

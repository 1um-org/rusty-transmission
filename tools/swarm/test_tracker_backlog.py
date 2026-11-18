"""BUG-68 regression: the swarm/soak tracker must accept a burst of simultaneous stop announces without SYN drops.
Run: python3 -I tools/swarm/test_tracker_backlog.py"""
import os, sys, threading, time, unittest, urllib.request

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tracker


class Backlog(unittest.TestCase):
    def test_queue_size(self):
        self.assertGreaterEqual(tracker.TrackerHTTPServer.request_queue_size, 128)

    def test_burst_has_no_syn_retransmit(self):
        srv = tracker.TrackerHTTPServer(("127.0.0.1", 0), tracker.Handler)
        threading.Thread(target=srv.serve_forever, daemon=True).start()
        port = srv.server_address[1]
        delays = []
        def go():
            t = time.time()
            try:
                urllib.request.urlopen("http://127.0.0.1:%d/announce?info_hash=%s&peer_id=-TR4140-aaaaaaaaaaaa&port=1&left=0&event=stopped&compact=1" % (port, "a" * 20), timeout=10).read()
            except Exception:
                pass
            delays.append(time.time() - t)
        ts = [threading.Thread(target=go) for _ in range(160)]
        [t.start() for t in ts]; [t.join() for t in ts]
        srv.shutdown()
        self.assertLess(max(delays), 0.9)


if __name__ == "__main__":
    unittest.main()

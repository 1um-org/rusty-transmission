import sys, threading, time, socket
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
class H(BaseHTTPRequestHandler):
    def do_GET(self):
        time.sleep(0.05); self.send_response(200); self.send_header("Content-Length","2"); self.end_headers(); self.wfile.write(b"ok")
    def log_message(self,*a): pass
qs = int(sys.argv[1])
class S(ThreadingHTTPServer):
    request_queue_size = qs
s = S(("127.0.0.1", 6969), H); threading.Thread(target=s.serve_forever, daemon=True).start()
import urllib.request
res=[]
def go():
    t=time.time(); urllib.request.urlopen("http://127.0.0.1:6969/").read(); res.append(time.time()-t)
ts=[threading.Thread(target=go) for _ in range(112)]
[t.start() for t in ts]; [t.join() for t in ts]
res.sort(); print("queue", qs, "max %.2f"%res[-1], "n>0.9s", sum(1 for r in res if r>0.9), "n>2.9s", sum(1 for r in res if r>2.9), "n>6.9s", sum(1 for r in res if r>6.9))

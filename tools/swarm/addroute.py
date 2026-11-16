#!/usr/bin/env python3
"""Add an IPv4 default route via the address of HOST (default: tracker) inside this container. Needs CAP_NET_ADMIN.
Python 3 standard library only (rtnetlink by hand: the images have no `ip`).

Why: libtransmission decides whether it may send UDP (UDP trackers, uTP, DHT) by connect()ing a UDP socket to a public
address (91.121.74.28:6969) to learn its source address (ip-cache.cc get_global_source_address). On a Docker network
with internal: true there is no default route, connect() fails, the daemon logs "Couldn't obtain source address in any IP
protocol, no network connections possible" and tr_udp_core::sendto() silently drops every UDP datagram to a non-loopback
destination (tr-udp.cc:300). Nothing is sent by connect(); the gateway chosen here is the tracker container, which does
not forward, so no packet can leave the swarm network even if a daemon tried.
"""
import socket
import struct
import sys

host = sys.argv[1] if len(sys.argv) > 1 else "tracker"
gw = socket.inet_aton(socket.gethostbyname(host))
RTM_NEWROUTE, NLM_F_REQUEST, NLM_F_ACK, NLM_F_EXCL, NLM_F_CREATE = 24, 1, 4, 0x200, 0x400
rtmsg = struct.pack("BBBBBBBBI", socket.AF_INET, 0, 0, 0, 254, 3, 0, 1, 0)  # family dst_len src_len tos table proto scope type flags
attr = struct.pack("HH", 8, 5) + gw                                       # RTA_GATEWAY
body = rtmsg + attr
hdr = struct.pack("IHHII", 16 + len(body), RTM_NEWROUTE, NLM_F_REQUEST | NLM_F_ACK | NLM_F_CREATE | NLM_F_EXCL, 1, 0)
s = socket.socket(socket.AF_NETLINK, socket.SOCK_RAW, 0)
s.bind((0, 0))
s.send(hdr + body)
resp = s.recv(4096)
err = struct.unpack("i", resp[16:20])[0]
if err not in (0, -17):  # -17 EEXIST: already there
    print("addroute: failed, errno %d" % -err)
    sys.exit(1)
print("default route via %s (%s) installed" % (host, socket.inet_ntoa(gw)))

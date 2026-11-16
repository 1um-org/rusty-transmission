#!/usr/bin/env python3
"""Self test of the differ (does the harness see a difference when there is one?). Stdlib only.
Run: python3 -I tools/rpcdiff/selftest.py"""
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import rpcdiff  # noqa: E402

LEG = rpcdiff.Legacy(os.path.join(os.path.dirname(os.path.abspath(__file__)), "requests", "legacy_keys.json"))


def resp(body, status=200, hdr=None):
    return {"status": status, "hdr": dict(hdr or {}), "body": body}


def diff(a, b):
    d = rpcdiff.Differ(LEG)
    rpcdiff.compare(d, resp(a), resp(b))
    return d


class T(unittest.TestCase):
    def kinds(self, a, b):
        return sorted((x["kind"], x["path"]) for x in diff(a, b).diffs)

    def test_identical(self):
        self.assertEqual(self.kinds('{"a":1,"b":[1,2]}', '{"a":1,"b":[1,2]}'), [])

    def test_missing_extra(self):
        self.assertEqual(self.kinds('{"a":1,"b":2}', '{"a":1,"c":2}'), [("extra-in-rust", "c"), ("missing-in-rust", "b")])

    def test_type(self):
        self.assertEqual(self.kinds('{"a":1}', '{"a":1.0}'), [("type", "a")])
        self.assertEqual(self.kinds('{"a":"1"}', '{"a":1}'), [("type", "a")])

    def test_value_and_array(self):
        self.assertEqual(self.kinds('{"a":[1,2]}', '{"a":[1,3]}'), [("value", "a[1]")])
        self.assertEqual(self.kinds('{"a":[1,2]}', '{"a":[1]}'), [("array-length", "a")])

    def test_numfmt(self):
        self.assertEqual(self.kinds('{"a":1e5}', '{"a":100000.0}'), [("numfmt", "a")])

    def test_key_order(self):
        self.assertEqual(self.kinds('{"a":1,"b":2}', '{"b":2,"a":1}'), [("key-order", "$")])

    def test_normalised_value_ignored_type_kept(self):
        self.assertEqual(self.kinds('{"added_date":1}', '{"added_date":999}'), [])
        self.assertEqual(self.kinds('{"addedDate":1}', '{"addedDate":"x"}'), [("type", "addedDate")])

    def test_normalised_listed(self):
        d = diff('{"result":{"torrents":[{"eta":1}]}}', '{"result":{"torrents":[{"eta":5}]}}')
        self.assertEqual([n[0] for n in d.norm], ["eta"])

    def test_table_format(self):
        a = '{"result":{"torrents":[["id","eta"],[1,2]]}}'
        b = '{"result":{"torrents":[["id","eta"],[2,9]]}}'
        self.assertEqual(self.kinds(a, b), [("value", "result.torrents[0].id")])

    def test_status_and_header(self):
        d = rpcdiff.Differ(LEG)
        rpcdiff.compare(d, resp("{}", 200, {"content-type": "a"}), resp("{}", 404, {"content-type": "b"}))
        self.assertEqual(sorted(x["kind"] for x in d.diffs), ["http-header", "http-status"])

    def test_text_session_id(self):
        d = rpcdiff.Differ(LEG)
        rpcdiff.compare(d, resp("<p>abc</p>", 409, {"x-transmission-session-id": "abc"}),
                        resp("<p>xyz</p>", 409, {"x-transmission-session-id": "xyz"}))
        self.assertEqual(d.diffs, [])

    def test_transport(self):
        d = rpcdiff.Differ(LEG)
        rpcdiff.compare(d, {"err": "ConnectionError: x"}, resp("{}"))
        self.assertEqual([x["kind"] for x in d.diffs], ["transport"])

    def test_legacy_conversion(self):
        b = LEG.conv_body({"jsonrpc": "2.0", "method": "torrent_get", "id": 5,
                           "params": {"ids": "recently_active", "fields": ["download_dir", "hash_string"]}})
        self.assertEqual(b, {"method": "torrent-get", "tag": 5,
                             "arguments": {"ids": "recently-active", "fields": ["downloadDir", "hashString"]}})
        b = LEG.conv_body({"jsonrpc": "2.0", "method": "session_set", "params": {"cache_size_mib": 1, "download_dir": "/x"}})
        self.assertEqual(b, {"method": "session-set", "arguments": {"cache-size-mb": 1, "download-dir": "/x"}})


if __name__ == "__main__":
    unittest.main()

#!/usr/bin/env python3
"""Run a difftest driver over one corpus directory, surviving crashes and hangs.

Usage: run_driver.py [--timeout SEC] [--batch N] <driver> <mode> <corpus-dir> <out-file>
Output is the driver's records concatenated; an input that kills the driver (signal, exit
code, timeout) gets a synthetic record "STATUS CRASH <why>" and the run resumes after it.
Sidecar <out-file>.crashes (only when something crashed): one tab-separated line per crash,
"<kind>\t<why>\t<culprit>\t<batch inputs in order up to and including the culprit, comma separated>",
kind = crash (a record without END), early (died before the first record), teardown (every record of the
batch was complete, the process died or hung afterwards, e.g. session close) or between (died or hung after a
record's END and before the next header; culprit = the next input, which the retry then runs again in a fresh process). Teardown and between events are not records
(the compared output is unchanged) and are counted separately in the summary line.
"""
import os
import subprocess
import sys


def main():
    args = sys.argv[1:]
    timeout = 300
    batch = 500
    for opt in ('--timeout', '--batch'):
        if opt in args:
            i = args.index(opt)
            if opt == '--timeout':
                timeout = int(args[i + 1])
            else:
                batch = int(args[i + 1])
            del args[i:i + 2]
    driver, mode, cdir, out = args[:4]
    files = sorted(os.listdir(cdir))
    try:
        os.remove(out + '.crashes')  # stale sidecar of an earlier run (own path only)
    except FileNotFoundError:
        pass
    i = 0
    crashes = 0
    teardown = 0
    between = 0
    events = []
    with open(out, 'wb') as o, open(out + '.stderr', 'wb') as err:
        while i < len(files):
            chunk = files[i:i + batch]
            why = None
            try:
                p = subprocess.run([driver, mode] + [os.path.join(cdir, f) for f in chunk], stdout=subprocess.PIPE, stderr=err, timeout=timeout)
                data, rc = p.stdout, p.returncode
                if rc != 0:
                    why = 'exit=%d' % rc if rc > 0 else 'signal=%d' % -rc
            except subprocess.TimeoutExpired as e:
                data, why = e.stdout or b'', 'timeout=%ds' % timeout
            # split into records
            recs = []
            cur = None
            for line in data.split(b'\n'):
                if line.startswith(b'== '):
                    cur = [line[3:].decode(), [line], False]
                    recs.append(cur)
                elif cur is not None and not cur[2]:
                    cur[1].append(line)
                    if line == b'END':
                        cur[2] = True
            done = 0
            blamed = 0
            for name, lines, complete in recs:
                if complete:
                    o.write(b'\n'.join(lines) + b'\n')
                    done += 1
                else:
                    o.write(b'== ' + name.encode() + b'\nSTATUS CRASH ' + (why or 'incomplete').encode() + b'\nEND\n')
                    crashes += 1
                    done += 1
                    blamed += 1
                    base = [os.path.basename(c) for c in chunk]
                    if os.path.basename(name) in base:
                        k = base.index(os.path.basename(name))
                    else:
                        k = len(chunk) - 1
                        print('WARNING: %s %s: record header %r not found in the batch, blaming its last input %s' % (os.path.basename(driver), mode, name, chunk[k]), file=sys.stderr)
                    events.append(('crash', why or 'incomplete', chunk[k], chunk[:k + 1]))
            if why is not None and blamed == 0 and done == len(chunk):
                # every record complete, the process died or hung after the last END (teardown)
                teardown += 1
                events.append(('teardown', why, chunk[-1], chunk))
            if why is not None and blamed == 0 and 0 < done < len(chunk):
                # died or hung after record `done`'s END and before the next header: blame the next input; the retry below
                # still resumes there in a fresh process, but the event is counted and its inputs are saved
                between += 1
                events.append(('between', why, chunk[done], chunk[:done + 1]))
            if why is None and done == len(chunk):
                i += len(chunk)
            else:
                if done == 0:  # died before the first record: blame the first file
                    o.write(b'== ' + chunk[0].encode() + b'\nSTATUS CRASH ' + (why or 'early').encode() + b'\nEND\n')
                    crashes += 1
                    done = 1
                    events.append(('early', why or 'early', chunk[0], chunk[:1]))
                i += done
    if events:
        with open(out + '.crashes', 'w') as c:
            for kind, w, culprit, prefix in events:
                c.write('%s\t%s\t%s\t%s\n' % (kind, w, culprit, ','.join(prefix)))
    extra = ', %d teardown crash/hang after the last record' % teardown if teardown else ''
    if between:
        extra += ', %d crash/hang between two records' % between
    print('%s %s: %d inputs, %d crash/hang%s' % (os.path.basename(driver), mode, len(files), crashes, extra))


if __name__ == '__main__':
    main()

#!/usr/bin/env python3
"""Run a difftest driver over one corpus directory, surviving crashes and hangs.

Usage: run_driver.py [--timeout SEC] [--batch N] <driver> <mode> <corpus-dir> <out-file>
Output is the driver's records concatenated; an input that kills the driver (signal, exit
code, timeout) gets a synthetic record "STATUS CRASH <why>" and the run resumes after it.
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
    i = 0
    crashes = 0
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
            for name, lines, complete in recs:
                if complete:
                    o.write(b'\n'.join(lines) + b'\n')
                    done += 1
                else:
                    o.write(b'== ' + name.encode() + b'\nSTATUS CRASH ' + (why or 'incomplete').encode() + b'\nEND\n')
                    crashes += 1
                    done += 1
            if why is None and done == len(chunk):
                i += len(chunk)
            else:
                if done == 0:  # died before the first record: blame the first file
                    o.write(b'== ' + chunk[0].encode() + b'\nSTATUS CRASH ' + (why or 'early').encode() + b'\nEND\n')
                    crashes += 1
                    done = 1
                i += done
    print('%s %s: %d inputs, %d crash/hang' % (os.path.basename(driver), mode, len(files), crashes))


if __name__ == '__main__':
    main()

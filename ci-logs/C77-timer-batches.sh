#!/bin/bash
for B in 2 3 4 5 6; do export B; /w/ci-logs/C77-timer-par.sh > /w/ci-logs/C77-timer-batch$B.out 2>&1; grep -vc "rc=0" /w/ci-logs/C77-timer-batch$B.out; done

# RW-31f S1b mutation helper (worker 100-S1b): apply/revert one named mutation of ev_loop.rs / timer_ev.rs (exact text
# replacement, unique match checked). Usage: python3 ci-logs/C100-S1b-mutations.py apply|revert|show <id>
import sys
W = '/Users/amartins/Desktop/1um/rusty-transmission/target/wt/C100-S1/'
EL = W + 'crates/libtransmission/src/ev_loop.rs'
TE = W + 'crates/libtransmission/src/timer_ev.rs'
M = {
 # ---- S1 fix (Task 1) ----
 'K1a': [(EL, "        let mut st = lk(&self.state);\n        while st.running.is_some_and(|(_, t)| t != me) {",
              "        let mut st = lk(&self.state);\n        while false /* MUT K1a: free returns without the wait */ && st.running.is_some_and(|(_, t)| t != me) {")],
 'K1b': [(EL, "                        st.running = Some((Running::Once, std::thread::current().id()));\n",
              "                        // MUT K1b: Activation::Once popped without the marker\n")],
 'K2a': [(EL, "    fn removal_wake(&mut self) -> bool {\n        if self.sched.polling",
              "    fn removal_wake(&mut self) -> bool {\n        if false /* MUT K2a: removal wake skipped */ && self.sched.polling")],
 'K2b': [(EL, "            let wake = st.sched.polling && !st.sched.wake_pending;\n",
              "            let wake = false /* MUT K2b: free does not wake */ && st.sched.polling && !st.sched.wake_pending;\n")],
 'K2c': [(EL, "                if st.freed {\n                    retval = -1;\n                    break;\n                }\n",
              "                if false /* MUT K2c: top of pass ignores freed */ && st.freed {\n                    retval = -1;\n                    break;\n                }\n")],
 'M5': [(EL, "        let mut st = lk(&self.state);\n        while st.running.is_some_and(|(_, t)| t != me) {",
             "        let mut st = lk(&self.state);\n        while st.running.is_some() /* MUT M5: free waits regardless of thread */ {")],
 'K6': [(EL, "                (now, due, st.seq, st.seq, st.sched.act_seq)\n",
             "                (now, due, st.seq, st.seq, st.sched.active.len() as u64 /* MUT K6: count-based snapshot */)\n"),
        (EL, "    fn run_active(&self, snap_end: Option<u64>) -> i32 {",
             "    fn run_active(&self, mut snap_end: Option<u64>) -> i32 {"),
        (EL, "                if let Some(end) = snap_end {\n                    if !st.sched.active.front().is_some_and(|(seq, _)| *seq <= end) {\n                        break;\n                    }\n                }\n",
             "                if let Some(end) = snap_end.as_mut() {\n                    if *end == 0 {\n                        break;\n                    }\n                    if !st.sched.active.is_empty() {\n                        *end -= 1;\n                    }\n                }\n")],
 'K7': [(EL, "if let Err(p) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.call(turn))) {",
             "if let Err(p) = Ok::<(), Box<dyn std::any::Any + Send>>(self.call(turn)) /* MUT K7: guard removed */ {")],
 'H2': [(EL, "        for (i, &(token, r, w)) in ready.iter().enumerate() {\n",
             "        for (i, &(token, r, w)) in ready.iter().enumerate() {\n            let n_fd0 = n;\n"),
        (EL, "            let again = st.fds.get(&fd).is_some_and(|e| {",
             "            let again = n != n_fd0 /* MUT H2: step 4 only when a callback of the fd ran */ && st.fds.get(&fd).is_some_and(|e| {")],
 'H6f': [(EL, "                    let Some(res) = st.events.get_mut(&id).and_then(|ev| ev.active.take()) else { continue };\n                    self.take_turn(&mut st, id, res)\n                };",
              "                    let Some(res) = st.events.get_mut(&id).and_then(|ev| ev.active.take()) else { continue };\n                    let t = self.take_turn(&mut st, id, res);\n                    if t.is_some() {\n                        /* MUT H6f: marker set in a second section */\n                        st.running = None;\n                        drop(st);\n                        std::thread::yield_now();\n                        lk(&self.state).running = Some((Running::Event(id), std::thread::current().id()));\n                    }\n                    t\n                };")],
 'H6q': [(EL, "                        match self.take_turn(&mut st, id, res) {\n                            Some(turn) => turn,\n",
              "                        match self.take_turn(&mut st, id, res) {\n                            Some(turn) => {\n                                /* MUT H6q: marker set in a second section */\n                                st.running = None;\n                                drop(st);\n                                std::thread::yield_now();\n                                lk(&self.state).running = Some((Running::Event(id), std::thread::current().id()));\n                                turn\n                            }\n")],
}
op, mid = sys.argv[1], sys.argv[2]
for f, a, b in M[mid]:
    if op == 'show':
        print(f'--- {f}\n-{a}\n+{b}')
        continue
    src, dst = (a, b) if op == 'apply' else (b, a)
    s = open(f).read()
    n = s.count(src)
    assert n == 1, f'{mid} {op}: {n} matches in {f}'
    open(f, 'w').write(s.replace(src, dst))
print(op, mid, 'ok')

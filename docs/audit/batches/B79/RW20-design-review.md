# RW-20 design review B79-R1 (opus), verdict FIX

The no-timer reading of D-691 is acceptable, and better than the literal reading. A tick would move UDP timeout and handle_message completions to a later loop turn, after the lock is released and after other ready events, which upstream does not do. Golden rw20c_udp_timeout_completes_inside_upkeep catches that. COORD records a DECISIONS row: the "deferred transport tick" wording of D-691/D-7100 is superseded.

Findings 1 and 2 must be fixed before coding. 3, 6 and 7 are needed in the design or goldens. 4, 5, 8 and 9 are low.

1. High: aliasing UB once onAnnounceDone/onScrapeDone_row take &mut self.
   - Where: the publish helpers call has_callback (announcer.rs:1824-1830, used at 1849/1909/1942). That goes torrent_announcer_of -> announcer_impl_of(session) -> root -> impl_ptr -> (*imp).torrents_.get.
   - Why: this reads the announcer through a pointer not derived from the protected &mut self. It is UB under Stacked Borrows, and under Tree Borrows too once self has been written. It is new with this design: on base the receivers are raw.
   - Required change: no session->root->impl lookup may run under &mut self. Pass callback presence in from self.torrents_ (a bool or &tr_torrent_announcer). Or build the events unconditionally and let deliver drop them when the entry has no callback; this is equivalent, because the helpers only build events. Audit the rest of onAnnounceDone, onScrapeDone, the walk and tierAnnounce for any other torrent_announcer_of/_ptr use.

2. Medium-high: deliver changes the semantics of a callback that removes or resets its torrent.
   - Where: design section 4 step 2 takes cb once and loops over all events with one tor.
   - Why: base dispatch (1833-1840) re-reads the entry before each event, so events after a removeTorrent are dropped. Upstream re-reads tier->tor->torrent_announcer in each publish. The design would deliver the remaining events, possibly to a torrent that was freed inline.
   - Required change: before each event, re-look up the entry and the torrent by id and stop if either is gone. Add a post-change test where the callback removes its own torrent's announcer state on the first of two or more events: no further events, ASan clean.

3. Medium: the section 2 claim "HTTP: no synchronous completion" is wrong.
   - Why: DEV web.610 (BUG-40, web.rs:756-763) completes an unparseable URL at once. WebMediator::run (session.rs:4424) -> run_in_session_thread -> runs inline on the session thread, which is the timer path. So an HTTP completion can arrive under the guard in tierAnnounce/multiscrape, and the debug TR_ASSERT!(empty) after the walk would abort debug builds.
   - Required change: remove that assert, or prove the URL case unreachable. State where such a completion lands (gate drain after the walk; base delivers it inline; upstream never completes it) and add one sentence to DEV web.610 or announcer.660.

4. Low: nested drain can reorder.
   - Why: drain runs after any root guard exits. If a callback inside deliver calls a root method (stopTorrent, resetTorrent), a queued completion would be delivered between two events of the completion in progress.
   - Required change: drain only at the outermost level, not while a delivery is running (a delivering: Cell<bool>, or drain only from the root/run_upkeep top).

5. Low, already on base: the root's &mut self is protected across completions.
   - Where: session.rs:6736 (closeImplPart2) and :6676 call tr_announcer_root::upkeep/startShutdown(&mut self). Any callback that reaches the root through announcer_impl_of or session.announcer_.as_mut() then does a foreign read, or makes a second &mut, on that protected Unique.
   - Required change: make the trait's upkeep/startShutdown take &self (the trait is in announcer.rs; session.rs compiles unchanged through auto-ref; the root only reads inner). Otherwise home it to RW-19 in writing.

6. Medium, documentation: order equals base, not upstream, in the re-entrant case.
   - Why: because of DEV announcer.660 (deferred delivery), golden rw20c_udp_timeout... pins [STARTED, NONE]. Upstream publishes the Error before on_announce_error (A:1063-1072). The callback's NONE is then removed by the STARTED push (A:845-848), giving [STARTED] with announceAt = now + retry.
   - Required change:
     - Fix the golden's comment ("upstream torrentAddAnnounce pushes...").
     - Change design section 5 "same order" to "same as base; differs from upstream only through DEV announcer.660".
     - Qualify the DEV 660 text "no event-order change": a re-entrant callback sees the tier after the update.
   - No code change: the real on_tracker_response never re-enters the announcer.

7. Medium: golden gaps.
   - (a) Per-row scrape interleaving is not pinned. An implementation that collects every row and then delivers passes all six goldens. Add a base-passing golden: two torrents on one scrape URL, a two-row response, and torrent A's callback records torrent B's tier.isScraping; expect true.
   - (b) Gate FIFO and the nested-drain rule (finding 4): unit test after the change (the gate does not exist on base).
   - (c) The remove-in-callback test from finding 2.

8. Low: test unsafe. 4 of the 9 can be avoided: the (*session).announcer_udp_ reads at rw20c_regress.rs:383, 416, 441 and 454 can go through rw20c_ref(session). The other 5 are needed (rw20c_ref, the ev.text deref, and the three unsafe-fn calls). rw20c_ref duplicates the helpers in announcer_test.rs:481 and rw20b_regress.rs:15. With the 4 removed, the base TOTAL in design section 7 becomes 1867 (1862 + 5), not 1871.

9. Low: plan fit.
   - Confirmed: no torrent.rs edits needed, no C61 files touched, and nothing outside announcer.rs calls the raw functions except the tests.
   - The commit's one line in tests/mod.rs will hit C77 BUG-84's one-line tests/mod.rs edit (in inflight-C.txt); a trivial merge, but list it.
   - Raw receiver list: complete for announcer.rs. Also list tr_torrent_announcer::getTier and getTierFromScrape (-> *mut tr_tier, 1669/1691; onScrapeDone still uses getTierFromScrape) and useNextTracker -> *mut tr_tracker (1333). Make them key/&mut lookups or say why they stay. The UDP and HTTP files need nothing for RW-20.
   - The unsafe estimate (82 -> about 45) is plausible; expect about 10-12 added rather than 8.

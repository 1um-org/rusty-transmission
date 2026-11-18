# BUG-43b (PF part): port_forwarding owner pattern and owned mediator

Finding: DHT-UDP-B2/B3 in port_forwarding.rs. The port-forwarding object took a `&mut` mediator and stored a `'static` raw pointer to it (transmute), and its timer captured `self as *mut Self` from a transient `&mut self`.

Fix (commit d9c0dfdf, see docs/audit/batches/C24/BUG-43b-fixer-note.md):
- `tr_port_forwarding_impl::new_raw(Box<dyn Mediator>)` boxes the object once and keeps the root pointer in `self_`. The timer captures `self_`. `mediator_` is an owned `Box` field declared last, so it drops after the timer.
- New owner handle `tr_port_forwarding_handle { root }`, same pattern as `tr_dht_handle`; `Box::from_raw` only in its Drop.
- `<dyn tr_port_forwarding>::create` takes `Box<dyn Mediator>`. The transmute and the raw mediator pointer are gone; five mediator `unsafe` blocks removed from natPulse/new.
- session.rs: `create(Box::new(PortForwardingMediator::new(this)))`; the `port_forwarding_mediator_` field and its placeholder are removed.
- No runtime behaviour change.

Rows (records commit, D-625):
- DEVIATIONS.md `port_forwarding.004`: text updated (owned Box mediator, no transmute); line 145 unchanged.
- DEVIATIONS.md `port_forwarding.007`: lines 198, 266, 295, 374, 436 became 200, 268, 296, 375, 437; text updated (root pointer captured in new_raw). Ids kept.
- DEVIATIONS.md `session.600` (new): session.rs 3654 (struct, field removed) and 8171 (construction), anchored `// [deviation: session.600]`.
- LEDGER.csv: note added to the port_forwarding.rs source row (D-3004).
- DECISIONS.md: D-3004.

Tests (port_forwarding::tests_bug43b):
- `bug43b_object_owns_its_mediator` (B3): type-level; fails to compile before (E0308 `expected &mut dyn Mediator, found Box<MockMediator>`), passes after. Logs: ci-logs/gr-C24-BUG-43b-before.log, ci-logs/gr-C24-BUG-43b-after.log.
- `bug43b_timer_fires_after_owner_mut_calls` (B2): passes before and after at runtime; the defect is only visible under Miri (Stacked Borrows).

Unsafe (`grep -c unsafe`): port_forwarding.rs 12 -> 9; session.rs 328 -> 328.

Gate evidence (this record commit):
- ci-logs/devcheck-C24-BUG-43b.log (devcheck over /w, 0 findings).
- line-check on session.rs and port_forwarding.rs: clean (see the docker run in the report).
- `cargo test -p libtransmission --lib port_forwarding`: see the report.

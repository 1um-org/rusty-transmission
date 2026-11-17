"""Panic/abort pattern for daemon logs, shared by driver.py (LOG-PANIC events) and analyse.py (section 7). BUG-57 (B9)."""
import re

PANIC_RE = re.compile(r"panicked at|\babort(?:ed)? \(core dumped\)|SIGABRT|SIGSEGV|RefCell|stack backtrace:", re.I)

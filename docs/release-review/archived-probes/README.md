# Archived probes

One-off investigations moved out of `tests/` on 2026-12-22. They assert behaviour that
has since changed (unbounded response reads, unserialized grid mutations) or are pinned
to specific old commits and file hashes. They are kept as evidence and are not expected
to run or pass. Current behaviour is covered by `tests/web_regressions.mjs`.

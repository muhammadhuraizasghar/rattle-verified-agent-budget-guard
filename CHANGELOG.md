# Changelog

## 0.1.0 — 2026-12-22

- BudgetGuard with reserve/commit/release/spend, typed refusals,
  and machine-checkable invariants.
- RingBuffer with oldest-first bounds-checked access and reported
  eviction; SortedList with rank/median queries.
- Rattle contract specification (`rattle/src/lib.rt`) with AnTT
  specs, default tactic, and loop invariant, written against
  anthropics/rattle examples; not yet compiled with the Rattle
  compiler (see README for the honest status).
- CLI demo/check commands, dependency-free benchmark example,
  integration test suite including a 10k-operation stress test.
- PolyForm Noncommercial License 1.0.0.

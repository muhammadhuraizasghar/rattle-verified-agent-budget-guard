# Changelog

## Unreleased

- `BudgetGuard::release_all` releases every open reservation at once
  and returns the total amount returned to the remaining budget, for
  run teardown and cancellation paths; spent is unchanged and
  released ids stay retired. Covered by a new integration test.
- Added `SECURITY.md` stating the security model plainly: the guard
  is in-process accounting, not a billing boundary, reservation ids
  are not capabilities, and the Rattle specification is unproved.
- Added `docs/troubleshooting.md` covering each `GuardError` variant,
  held-budget surprises from open reservations, ring-buffer indexing
  after wraparound, and the upper-median convention.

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

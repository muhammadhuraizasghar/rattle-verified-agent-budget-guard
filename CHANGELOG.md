# Changelog

## Unreleased
- Reservation id exhaustion is a refusal, not a wrap: at the end of
  the `u64` id space `reserve` returns the new
  `GuardError::ReservationIdsExhausted` with state unchanged,
  instead of overflowing the counter and aliasing a retired id
- Added `BudgetGuard::can_afford` (admission pre-check that holds
  nothing), `RingBuffer::pop_newest` (roll back the last recorded
  event) and `SortedList::percentile` (nearest-rank, for p95 step
  costs; `None` on empty or `pct > 100`)
- Added runnable `examples/cost_percentiles.rs`; README interface
  table and test count updated (25 integration + 1 unit + 1 doc)
- Added `BudgetGuard::reserve_all`: atomic batch reservation for
  pipelined steps that must run together; either every reservation
  is admitted or none is, including overflowing totals, with state
  unchanged on refusal. `reserved_for` inspects an open reservation
- Added `RingBuffer::pop_oldest` for consumers that drain recent
  events in order instead of only peeking; covered after wraparound
  and after a full drain
- Added `SortedList::count_of` and `remove_one` (duplicate-aware),
  for correcting a recorded step cost without rebuilding the list
- CLI demo flags accept `--cap=500` as well as `--cap 500`, and a
  repeated flag is an error instead of last-one-wins; README
  interface table and test count updated (22 integration + 1 doc)

- `RingBuffer::new` now refuses absurd capacities with the new
  `GuardError::CapacityTooLarge` variant instead of panicking with
  "capacity overflow" inside `Vec::with_capacity`, keeping the
  refusals-are-values rule at construction time
- Added `RingBuffer::iter`, an allocation-free oldest-first
  iterator; `to_vec` is now built on it. Covered after wraparound,
  at capacity 1, and after clear-and-reuse
- CLI demo flags are parsed strictly: unknown flags, missing
  values and non-numeric values exit with code 2 and usage instead
  of silently falling back to defaults (`--cap abc` previously ran
  with cap 2000); `check` rejects extra arguments
- Added runnable `examples/pipelined_reservations.rs` (concurrent
  reservations, refused over-commit, release, `release_all`
  teardown) and README notes for `release_all`, `iter`, strict
  flags and the troubleshooting/security guides; test count
  corrected to 19 integration tests + 1 doc-test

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

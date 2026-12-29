# Troubleshooting

Symptoms below are stated in terms of the public API in `src/lib.rs`.
Every refusal is a typed `GuardError`; none of these paths panic, and
a refused operation always leaves the guard state unchanged, so it is
safe to inspect `spent()`, `reserved()` and `remaining()` after any
error and decide what to do next.

## `BudgetExceeded` even though total spend looks low

`remaining()` is `cap - spent - reserved`, not `cap - spent`. Open
reservations hold budget until they are committed or released. If an
agent step reserved an estimate and then failed without releasing,
that amount stays held. Check `open_reservations()` and `reserved()`;
release abandoned reservations, or call `release_all()` when tearing
down a run, which returns the total amount released. The error itself
carries `requested`, `remaining` and `cap`, so log all three before
deciding whether the cap or the estimate is wrong.

## `CommitExceedsReservation` after a model call

The actual cost exceeded the estimate you reserved. The reservation
is still open and nothing was spent: the guard refuses rather than
silently overspending. Options, in order of preference:

1. Reserve a realistic maximum up front (for example the model's
   max output tokens priced at the output rate, plus input), then
   commit the actual; the unused part returns to `remaining()`.
2. If the overage is real and must be paid, release the reservation
   and `spend` the actual amount, which succeeds only if the full
   actual fits in the remaining budget.
3. Never retry the same commit in a loop; it will keep failing until
   the reservation or the budget changes.

## `UnknownReservation` on commit or release

The id is not open. The usual causes are committing the same
reservation twice, releasing after committing, or using an id from a
previous `BudgetGuard` instance (for example after a restart, when
ids restart from 1 in the new guard but refer to nothing). Ids are
never reused within one guard, so an unknown id is always a caller
bug or a stale handle, never an alias for a live reservation. Treat
it as a logic error to fix, not a condition to retry.

## Demo stops earlier than expected

`cargo run -- demo --cap 2000 --steps 50` stops at the first refused
step by design: the loop reserves an estimate per step, and when the
estimate exceeds the remaining budget it prints the refusal and ends
cleanly instead of overspending. Raise `--cap`, lower `--steps`, or
change `--seed` to see a longer run; the seed makes the sequence
deterministic, so the same flags always stop at the same step.

## `RingBuffer::new` returns `ZeroCapacity`, or `get` returns `OutOfBounds`

Capacity must be at least 1; there is no unbounded mode. Indexing is
oldest-first: `get(0)` is the oldest stored element, and valid
indices are `0..len`, not `0..capacity`. After wraparound, `get(0)`
moves with the buffer, so snapshot with `to_vec()` if you need a
stable view while pushing continues. `push` returns the evicted
element when full; if eviction would lose data you care about, check
`is_full()` before pushing.

## `SortedList::median` returns the upper middle element

For an even number of elements, `median()` returns
`items[len / 2]`, the upper of the two middle values, rather than an
average. That keeps the return type `Option<&T>` for any `T: Ord`.
If you need a numeric median, read `as_slice()` and average the two
middle elements yourself.

## The Rattle contracts do not compile

Expected at this stage: the specification in `rattle/` has not been
compiled or proved with the Rattle compiler, which needs roughly
32 GiB of memory and several hours to build and is a research
preview. The Rust crate is the executable reference; `cargo test`
and `cargo run -- check` exercise every contract clause at runtime.
See the status section in the README before citing the contracts.

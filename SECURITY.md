# Security Policy

## Reporting a vulnerability

Please report suspected vulnerabilities privately through GitHub's
private vulnerability reporting for this repository. If a report
involves a way to spend past a cap, include a minimal sequence of
`reserve` / `commit` / `release` / `spend` calls that reproduces it;
do not include real API keys, provider invoices, or user data.

## Security model

`BudgetGuard` is an in-process accounting control. Its guarantees,
checked by the test suite including a 10,000-operation stress test,
are that `spent + reserved <= cap` after every public call, that a
refused operation leaves the state unchanged, and that reservation
ids are issued monotonically and never reused, so a stale id cannot
alias a later reservation.

What it does not provide:

- **It is not a billing boundary.** The guard only knows the amounts
  the caller reports. If a model or tool call costs more than the
  amount committed, or the caller forgets to commit at all, the real
  provider bill can exceed the cap. Reserve the maximum possible cost
  before the call, commit the provider-reported actual afterwards,
  and treat `CommitExceedsReservation` as an incident worth logging,
  not a routine error.
- **Reservation ids are not capabilities.** `ReservationId` values
  are sequential `u64`s and trivially guessable. Never expose them
  to untrusted callers as proof of ownership; keep the guard behind
  your own authenticated service boundary.
- **No persistence or crash recovery.** State lives in memory. If
  the process restarts mid-flight, open reservations are lost and
  `spent` resets to zero unless the caller persists and restores it.
  A restart loop can therefore defeat a cap that is only enforced
  in-process.
- **Single-process accounting.** Two processes each holding a guard
  with cap `N` can spend `2N` between them. For a fleet-wide cap,
  put the guard in one coordinating service or back it with a shared
  store; this crate deliberately has no storage layer.
- **The Rattle specification is unproved.** `rattle/src/lib.rt`
  states the contracts, but it has not been compiled or proved with
  the Rattle compiler (see the README status section). The verified
  artefact today is the Rust reference implementation and its tests;
  do not cite the contracts as a formal proof.

## Caller responsibilities

- Choose units that cannot overflow your cost model: amounts are
  `u64`, and the guard's arithmetic relies on the invariant
  `spent + reserved <= cap` to stay exact.
- Handle every `GuardError` variant. Refusals are values precisely
  so an agent loop can stop cleanly; ignoring a refusal and calling
  the provider anyway voids the guarantee.
- On shutdown or cancellation, release open reservations (or call
  `release_all`) so a long-lived guard does not leak budget into
  reservations nobody will settle.

## Supported versions

Only the latest release on the `main` branch receives security
fixes. The crate has no external dependencies.

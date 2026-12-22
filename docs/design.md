# Design: contract-specified agent budget guard

## Problem

An agent loop that calls models and tools spends money or tokens on
every step, but the exact cost of a step is known only after it
runs. The usual failure modes are:

1. No cap at all — the loop runs until an external limit kills it.
2. A cap checked only before the loop — concurrent or pipelined
   steps each see the same remaining budget and over-commit it.
3. A cap enforced by panicking — the agent dies mid-plan instead
   of stopping cleanly with its state intact.

## Approach: contracts first

[Rattle](https://github.com/anthropics/rattle) is Anthropic's
Rust-like dependently-typed language in which functions carry
`requires`/`ensures` contracts expressed in AnTT, its proof
assistant, with the goal of proving programs down to the
executable. That is exactly the shape this problem wants: the
budget invariant is small, arithmetic, and worth stating precisely.

This project therefore has two layers with one interface:

- `rattle/src/lib.rt` — the specification. Each operation states
  its precondition and every case of its result and new state.
- The Rust crate — the executable reference. Each module header
  restates its contract, refusals are typed errors, and
  `check_invariants()` makes the predicates machine-checkable.

## Invariants

BudgetGuard, before and after every public call:

- I1 `spent <= cap`
- I2 `reserved_total <= cap - spent` (never over-committed)
- I3 `remaining == cap - spent - reserved_total`
- I4 a refused operation leaves the state unchanged

RingBuffer: `len <= capacity`; `get(i)` succeeds exactly when
`i < len`, oldest first; pushing onto a full buffer evicts and
reports the oldest element.

SortedList: elements are non-decreasing at all times; `insert`
returns an index separating `<= value` from `>= value`.

## Why reserve/commit

`spend(amount)` alone cannot express "this step will cost at most
400". Reservations hold budget against an estimate, `commit`
settles with the actual cost and returns the difference, and
`release` abandons a failed step. Because reserved amounts count
against `remaining`, two in-flight steps cannot both spend the
same budget — the property a plain counter check cannot give.

Reservation ids are issued monotonically and never reused, so a
stale id from a finished step can never settle a later step's
reservation by accident.

## Verification status and limits

The Rust reference is verified by its test suite, including a
deterministic 10,000-operation stress test asserting I1-I3 after
every operation and refusal-atomicity tests for I4.

The Rattle specification has not been compiled or proved: the
Rattle compiler build needs roughly 32 GiB of memory and several
hours, beyond this project's development environment, and Rattle
is a research preview that its own README says is not maintained,
not security-audited, x86-64 Linux only, and not for production.
The contracts are written to the syntax of the upstream examples
and skill guide and are intended as a proof target, not presented
as a completed proof. Weakening a contract to make it provable
would defeat the purpose; if a clause cannot be proved as stated,
that is a finding about the design, to be reported rather than
edited away.

## Alternatives considered

- **Runtime checks only, no contracts.** Simpler, but the
  invariant then lives in comments and tests rather than in a
  form a prover — or a careful reviewer — can check clause by
  clause.
- **A general agent framework.** Out of scope: this is one
  reusable guard with a designed interface, meant to be vendored
  into a runtime, not a framework competing with one.
- **Floating-point money.** Rejected: budgets are integer tokens
  or minor currency units, so arithmetic is exact and the
  contracts stay linear.

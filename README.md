# rattle-verified-agent-budget-guard

An agent budget guard specified with Rattle `requires`/`ensures` contracts — budget never negative, reservations never over-committed, sorted insertion stays sorted — with a runnable Rust reference implementation of the same interface.

Agent loops fail expensively when cost control is an afterthought: a loop reserves nothing, calls a model, and discovers the bill afterwards. This project treats the budget as a contract. Every operation states what it requires and what it guarantees, in the style of [Rattle](https://github.com/anthropics/rattle), Anthropic's Rust-like dependently-typed language where contracts are proved in AnTT down to the executable. The Rust crate is the executable reference for exactly those contracts, so the behaviour can be run, tested and reused today.

## What is inside

| Piece | Interface | Guarantees |
|---|---|---|
| `BudgetGuard` | `reserve` / `reserve_all` / `commit` / `release` / `release_all` / `spend` / `can_afford` | `spent + reserved <= cap` always; refusals leave state unchanged; reservation ids never reused |
| `RingBuffer<T>` | `push` / `get` / `oldest` / `newest` / `iter` / `pop_oldest` / `pop_newest` | `len <= capacity`; oldest-first access; eviction reported, never silent |
| `SortedList<T>` | `insert` / `contains` / `rank` / `median` / `percentile` / `count_of` / `remove_one` | non-decreasing order at all times; insertion index separates `<= value` from `>= value` |

## Run it

Requires a Rust toolchain (stable, edition 2021). No dependencies.

```bash
cargo test                              # full test suite
cargo run -- demo --cap 2000 --steps 50 # simulated agent loop
cargo run -- check                      # invariant spot-checks
cargo run --release --example benchmark # micro-benchmarks
cargo run --release --example cost_percentiles # p95 budgeting walkthrough
```

Demo output (deterministic, seed 42):

```text
agent budget demo: cap=2000 max_steps=50 seed=42
step   1: estimate= 50 actual= 46 spent=46 remaining=1954
...
step  17: estimate=163 actual=139 spent=1962 remaining=38
step  18: refused (budget exceeded: requested 125 with 38 remaining of cap 2000); stopping cleanly
done: steps_completed=17 spent=1962 remaining=38 cap=2000 median_step_cost=108
invariants: OK (spent + reserved <= cap at every step)
```

Verified locally: 25 integration tests + 1 unit test + 1 doc-test passing, including the 10,000-operation stress test. Micro-benchmarks on the development machine: reserve+commit ~22 ns/op, ring push ~2 ns/op over 1,000,000 operations each.

## Use it as a library

```rust
use rattle_verified_agent_budget_guard::BudgetGuard;

let mut guard = BudgetGuard::new(1_000);          // token cap
let reservation = guard.reserve(400)?;             // estimate before the call
guard.commit(reservation, 350)?;                   // actual cost after
assert_eq!(guard.remaining(), 650);
assert!(guard.spend(651).is_err());                // refused, unchanged
```

## The Rattle specification

`rattle/src/lib.rt` states the same interface with contracts, for example:

```rattle
#[total]
pub fn try_reserve(&mut self, amount: u64) -> bool
    requires { self.old.spent + self.old.reserved ≤ self.old.cap }
    ensures admitted_state {
        result ≡ true →
        self.new.reserved ≡ self.old.reserved + amount
    }
    ensures refused_state {
        result ≡ false → self.new.reserved ≡ self.old.reserved
    }
    ensures invariant {
        self.new.spent + self.new.reserved ≤ self.new.cap
    }
```

Supporting files follow the layout from the Rattle skill guide: `rattle/specs/Lib.antt` (specification predicates such as `sorted` and `IsAt`), `rattle/proofs/Lib.antt` (default tactic), `rattle/proofs/Invariants.antt` (loop invariant for sorted insertion), and `rattle/BUILD.bazel`.

### Status of the Rattle specification — read this before citing it

Honest limits, stated plainly:

- The Rattle code was written against the syntax and examples in `anthropics/rattle` (README contract example and `skills/rattle/SKILL.md`), but it has **not been compiled or proved with the Rattle compiler**. Building that compiler needs roughly 32 GiB of memory and several hours, which the development environment for this project does not have. Treat the contracts as a specification to prove, not as a completed proof.
- Rattle itself is a research preview: not maintained, not security-audited, x86-64 Linux only, and explicitly not for production use, per its own README.
- What **is** verified here is the Rust reference: the test suite exercises every contract clause above, including a 10,000-operation deterministic stress test that asserts the invariants after each step.

If you have a Rattle toolchain, `rattle/BUILD.bazel` is the entry point; open goals should be answered from the compiler's printed facts, and field names in `proofs/Invariants.antt` adjusted to the generated records if they differ.

## Design decisions

- **Refusals are values.** Every guard failure is a typed `GuardError`, never a panic, and a refused operation leaves the state unchanged — an agent loop must be able to stop cleanly mid-plan.
- **Reserve/commit, not just spend.** Model and tool costs are estimates before the call and exact only after it; reservations make concurrent or pipelined steps unable to over-commit the same budget.
- **No dependencies.** The crate builds offline with only `std`, so it can be vendored into an agent runtime without supply-chain weight.
- **Contracts first, code second.** Each Rust module header restates its Rattle contract, and `check_invariants()` exposes the same predicates at runtime for tests and debug builds.

Pipelined steps sharing one budget (concurrent reservations, a
refused over-commit, cancellation, and `release_all` teardown) are
a runnable example:

```bash
cargo run --release --example pipelined_reservations
```

Operational notes: demo flags are parsed strictly, so
`demo --cap abc`, a missing flag value, or an unknown flag exits
with code 2 and a usage message instead of silently running with
defaults. `RingBuffer::new` likewise refuses absurd capacities
with `GuardError::CapacityTooLarge` rather than panicking in the
allocator, keeping the refusals-are-values rule at construction
time too. See [docs/troubleshooting.md](docs/troubleshooting.md)
for each `GuardError` variant and [SECURITY.md](SECURITY.md) for
what the guard does and does not guarantee.

More detail in [docs/design.md](docs/design.md). A two-page project summary is at [docs/rattle-verified-agent-budget-guard.pdf](docs/rattle-verified-agent-budget-guard.pdf).

## License

PolyForm Noncommercial License 1.0.0 — free for local, personal and non-commercial use. Commercial use is forbidden without prior written permission from the licensor. Full text in [LICENSE](LICENSE).

Required Notice: Copyright (c) 2026 Muhammad Huraiz Asghar

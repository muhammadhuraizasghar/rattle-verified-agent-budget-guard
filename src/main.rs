//! CLI demo: simulate an agent loop spending against a budget cap.
//!
//! Usage:
//!   cargo run -- demo [--cap N] [--steps N] [--seed N]
//!   cargo run -- check
//!
//! `demo` runs a deterministic pseudo-random agent: each step
//! reserves an estimated cost, then commits a lower actual cost.
//! When the guard refuses a reservation the loop stops cleanly and
//! prints the final accounting. `check` runs the invariant suite.

use rattle_verified_agent_budget_guard::{BudgetGuard, RingBuffer, SortedList};

fn next_rand(state: &mut u64) -> u64 {
    // xorshift64*: deterministic across platforms and runs.
    let mut x = *state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    x.wrapping_mul(0x2545_F491_4F6C_DD1D)
}

fn demo(cap: u64, steps: usize, seed: u64) {
    let mut guard = BudgetGuard::new(cap);
    let mut recent: RingBuffer<u64> = RingBuffer::new(8).expect("capacity 8");
    let mut costs: SortedList<u64> = SortedList::new();
    let mut state = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };

    println!("agent budget demo: cap={cap} max_steps={steps} seed={seed}");
    let mut completed = 0usize;
    for step in 1..=steps {
        let estimate = 50 + next_rand(&mut state) % 200; // 50..=249
        match guard.reserve(estimate) {
            Ok(id) => {
                let actual = estimate - next_rand(&mut state) % (estimate / 2 + 1);
                guard.commit(id, actual).expect("actual <= estimate");
                recent.push(actual);
                costs.insert(actual);
                completed += 1;
                println!(
                    "step {step:>3}: estimate={estimate:>3} actual={actual:>3} \
                     spent={} remaining={}",
                    guard.spent(),
                    guard.remaining()
                );
            }
            Err(e) => {
                println!("step {step:>3}: refused ({e}); stopping cleanly");
                break;
            }
        }
    }
    println!(
        "done: steps_completed={completed} spent={} remaining={} cap={} \
         median_step_cost={} recent_costs={:?}",
        guard.spent(),
        guard.remaining(),
        guard.cap(),
        costs.median().copied().unwrap_or(0),
        recent.to_vec()
    );
    assert!(guard.check_invariants());
    assert!(recent.check_invariants());
    assert!(costs.check_invariants());
    println!("invariants: OK (spent + reserved <= cap at every step)");
}

fn check() {
    let mut guard = BudgetGuard::new(100);
    assert!(guard.spend(100).is_ok());
    assert!(guard.spend(1).is_err());
    assert_eq!(guard.remaining(), 0);
    let mut ring: RingBuffer<i32> = RingBuffer::new(3).unwrap();
    assert_eq!(ring.push(1), None);
    assert_eq!(ring.push(2), None);
    assert_eq!(ring.push(3), None);
    assert_eq!(ring.push(4), Some(1));
    assert_eq!(ring.to_vec(), vec![&2, &3, &4]);
    let mut sorted = SortedList::new();
    for v in [5, 1, 4, 1, 3] {
        sorted.insert(v);
    }
    assert_eq!(sorted.as_slice(), &[1, 1, 3, 4, 5]);
    println!("check: all invariant spot-checks passed");
}

fn parse_u64(args: &[String], flag: &str, default: u64) -> u64 {
    args.windows(2)
        .find(|w| w[0] == flag)
        .and_then(|w| w[1].parse().ok())
        .unwrap_or(default)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("demo") | None => {
            let cap = parse_u64(&args, "--cap", 2_000);
            let steps = parse_u64(&args, "--steps", 50) as usize;
            let seed = parse_u64(&args, "--seed", 42);
            demo(cap, steps, seed);
        }
        Some("check") => check(),
        Some(other) => {
            eprintln!("unknown command: {other}\nusage: demo [--cap N] [--steps N] [--seed N] | check");
            std::process::exit(2);
        }
    }
}

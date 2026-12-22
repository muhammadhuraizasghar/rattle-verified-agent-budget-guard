//! Dependency-free micro-benchmark: `cargo run --release --example benchmark`

use rattle_verified_agent_budget_guard::{BudgetGuard, RingBuffer, SortedList};
use std::time::Instant;

fn main() {
    let n = 1_000_000u64;

    let start = Instant::now();
    let mut guard = BudgetGuard::new(u64::MAX / 2);
    for _ in 0..n {
        let id = guard.reserve(100).unwrap();
        guard.commit(id, 90).unwrap();
    }
    let budget_ns = start.elapsed().as_nanos() as f64 / n as f64;

    let start = Instant::now();
    let mut ring: RingBuffer<u64> = RingBuffer::new(1024).unwrap();
    for i in 0..n {
        ring.push(i);
    }
    let ring_ns = start.elapsed().as_nanos() as f64 / n as f64;

    let start = Instant::now();
    let mut sorted: SortedList<u64> = SortedList::new();
    let mut state = 42u64;
    for _ in 0..100_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        sorted.insert(state % 1_000_000);
    }
    let sorted_ns = start.elapsed().as_nanos() as f64 / 100_000.0;

    println!("reserve+commit : {budget_ns:8.1} ns/op over {n} ops");
    println!("ring push      : {ring_ns:8.1} ns/op over {n} ops");
    println!("sorted insert  : {sorted_ns:8.1} ns/op over 100000 ops (growing list)");
    assert!(guard.check_invariants() && ring.check_invariants() && sorted.check_invariants());
}

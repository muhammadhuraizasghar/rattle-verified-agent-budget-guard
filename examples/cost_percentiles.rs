//! Budget the next agent step from the p95 of recent step costs:
//! check affordability before reserving, keep recent costs in a
//! ring buffer, and roll back a mis-recorded event with pop_newest.
//!
//! Run: cargo run --release --example cost_percentiles

use rattle_verified_agent_budget_guard::{BudgetGuard, RingBuffer, SortedList};

fn main() {
    let mut guard = BudgetGuard::new(2_000);
    let mut recent: RingBuffer<u64> = RingBuffer::new(8).expect("capacity 8");
    let mut costs: SortedList<u64> = SortedList::new();

    for actual in [120, 95, 210, 130, 88, 340, 105, 150, 98, 175] {
        guard.spend(actual).expect("within cap");
        recent.push(actual);
        costs.insert(actual);
    }
    // A duplicated telemetry event was recorded; undo the newest
    // entry. Note the push already evicted the oldest event from
    // the full ring, and pop_newest does not restore it: eviction
    // is reported at push time precisely so callers can log it.
    recent.push(999);
    assert_eq!(recent.pop_newest(), Some(999));

    let p50 = costs.percentile(50).copied().unwrap_or(0);
    let p95 = costs.percentile(95).copied().unwrap_or(0);
    println!(
        "spent={} remaining={} median_step={} p95_step={} recent={:?}",
        guard.spent(),
        guard.remaining(),
        p50,
        p95,
        recent.to_vec()
    );
    if guard.can_afford(p95) {
        let reservation = guard.reserve(p95).expect("can_afford agreed");
        println!("reserved p95 estimate {p95} for the next step");
        guard.release(reservation).expect("open reservation");
    } else {
        println!("p95 step no longer fits; stop or switch to a cheaper model");
    }
    assert!(guard.check_invariants());
}

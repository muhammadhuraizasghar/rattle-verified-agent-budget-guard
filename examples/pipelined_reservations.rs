//! Runnable example: pipelined agent steps sharing one budget.
//!
//! Run: `cargo run --release --example pipelined_reservations`
//!
//! Three model/tool calls are planned before any of them finishes,
//! so each reserves its estimate up front. The guard refuses a
//! fourth reservation that would over-commit the cap, one call is
//! cancelled (release), one settles under its estimate (commit), and
//! a simulated run cancellation tears the rest down with
//! `release_all`. Recent settled costs are kept in a `RingBuffer`
//! and scanned with `iter()` without allocating.

use rattle_verified_agent_budget_guard::{BudgetGuard, RingBuffer};

fn main() {
    let mut guard = BudgetGuard::new(1_000);
    let mut recent: RingBuffer<u64> = RingBuffer::new(8).unwrap();

    // Plan three concurrent steps: estimates 400 + 350 + 200 = 950.
    let search = guard.reserve(400).unwrap();
    let summarise = guard.reserve(350).unwrap();
    let translate = guard.reserve(200).unwrap();
    println!(
        "reserved 950 of 1000, remaining {}",
        guard.remaining()
    );

    // A fourth step cannot over-commit what is already reserved.
    match guard.reserve(100) {
        Err(e) => println!("fourth step refused as expected: {e}"),
        Ok(_) => panic!("over-commit must be refused"),
    }

    // Search settles under estimate; the unused 60 returns.
    guard.commit(search, 340).unwrap();
    recent.push(340);
    println!(
        "search committed 340, spent {} remaining {}",
        guard.spent(),
        guard.remaining()
    );

    // Translate is cancelled before it runs.
    guard.release(translate).unwrap();
    println!("translate released, remaining {}", guard.remaining());

    // The run is cancelled while summarise is still open: teardown
    // releases everything outstanding in one call.
    let returned = guard.release_all();
    println!(
        "teardown release_all returned {returned}, spent {} remaining {} open {}",
        guard.spent(),
        guard.remaining(),
        guard.open_reservations()
    );
    // The released id stays retired.
    assert!(guard.commit(summarise, 10).is_err());

    let recent_total: u64 = recent.iter().sum();
    println!("recent settled costs total {recent_total} over {} step(s)", recent.len());
    assert!(guard.check_invariants());
    assert_eq!(guard.spent(), 340);
    assert_eq!(guard.remaining(), 660);
    println!("invariants: OK");
}

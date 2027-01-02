use rattle_verified_agent_budget_guard::{
    BudgetGuard, GuardError, ReservationId, RingBuffer, SortedList,
};

// ---- BudgetGuard -------------------------------------------------

#[test]
fn reserve_commit_returns_unused_budget() {
    let mut g = BudgetGuard::new(1_000);
    let id = g.reserve(400).unwrap();
    assert_eq!(g.remaining(), 600);
    g.commit(id, 350).unwrap();
    assert_eq!(g.spent(), 350);
    assert_eq!(g.remaining(), 650);
    assert!(g.check_invariants());
}

#[test]
fn over_budget_reservation_refused_and_state_unchanged() {
    let mut g = BudgetGuard::new(100);
    g.spend(60).unwrap();
    let err = g.reserve(41).unwrap_err();
    assert_eq!(
        err,
        GuardError::BudgetExceeded { requested: 41, remaining: 40, cap: 100 }
    );
    assert_eq!(g.spent(), 60);
    assert_eq!(g.remaining(), 40);
    assert_eq!(g.open_reservations(), 0);
}

#[test]
fn concurrent_reservations_cannot_over_commit() {
    let mut g = BudgetGuard::new(100);
    let a = g.reserve(70).unwrap();
    assert!(g.reserve(31).is_err());
    let b = g.reserve(30).unwrap();
    assert_eq!(g.remaining(), 0);
    assert!(g.is_exhausted());
    g.release(a).unwrap();
    assert_eq!(g.remaining(), 70);
    g.commit(b, 30).unwrap();
    assert_eq!(g.spent(), 30);
    assert!(g.check_invariants());
}

#[test]
fn commit_above_reservation_refused() {
    let mut g = BudgetGuard::new(500);
    let id = g.reserve(100).unwrap();
    assert!(matches!(
        g.commit(id, 101),
        Err(GuardError::CommitExceedsReservation { .. })
    ));
    // Reservation is still open and settleable after the refusal.
    g.commit(id, 100).unwrap();
    assert_eq!(g.spent(), 100);
}

#[test]
fn double_settle_and_unknown_ids_refused() {
    let mut g = BudgetGuard::new(500);
    let id = g.reserve(10).unwrap();
    g.commit(id, 10).unwrap();
    assert!(matches!(g.commit(id, 0), Err(GuardError::UnknownReservation { .. })));
    assert!(matches!(g.release(id), Err(GuardError::UnknownReservation { .. })));
}

#[test]
fn exact_cap_spend_then_exhausted() {
    let mut g = BudgetGuard::new(42);
    g.spend(42).unwrap();
    assert!(g.is_exhausted());
    assert!(g.spend(1).is_err());
    assert_eq!(g.spent(), 42);
}

#[test]
fn zero_cap_admits_only_zero_spend() {
    let mut g = BudgetGuard::new(0);
    assert!(g.spend(0).is_ok());
    assert!(g.spend(1).is_err());
    assert!(g.check_invariants());
}

#[test]
fn ids_are_never_reused() {
    let mut g = BudgetGuard::new(1_000);
    let a = g.reserve(1).unwrap();
    g.release(a).unwrap();
    let b = g.reserve(1).unwrap();
    assert_ne!(a, b);
}

/// Deterministic stress: 10k mixed operations, invariants after each.
#[test]
fn stress_mixed_operations_keep_invariants() {
    let mut g = BudgetGuard::new(10_000);
    let mut state = 0x1234_5678_9ABC_DEF0u64;
    let mut open = Vec::new();
    for _ in 0..10_000 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        match state % 4 {
            0 => {
                if let Ok(id) = g.reserve(state % 300) {
                    open.push(id);
                }
            }
            1 => {
                if let Some(id) = open.pop() {
                    let _ = g.commit(id, state % 300);
                }
            }
            2 => {
                if let Some(id) = open.pop() {
                    let _ = g.release(id);
                }
            }
            _ => {
                let _ = g.spend(state % 50);
            }
        }
        assert!(g.check_invariants());
        assert!(g.spent() <= g.cap());
    }
}

// ---- RingBuffer --------------------------------------------------

#[test]
fn ring_evicts_oldest_and_reports_it() {
    let mut r: RingBuffer<i32> = RingBuffer::new(3).unwrap();
    assert_eq!(r.push(1), None);
    assert_eq!(r.push(2), None);
    assert_eq!(r.push(3), None);
    assert!(r.is_full());
    assert_eq!(r.push(4), Some(1));
    assert_eq!(r.push(5), Some(2));
    assert_eq!(r.to_vec(), vec![&3, &4, &5]);
    assert_eq!(r.oldest(), Some(&3));
    assert_eq!(r.newest(), Some(&5));
    assert!(r.check_invariants());
}

#[test]
fn ring_bounds_checked_access() {
    let mut r: RingBuffer<i32> = RingBuffer::new(2).unwrap();
    assert!(matches!(r.get(0), Err(GuardError::OutOfBounds { .. })));
    r.push(7);
    assert_eq!(r.get(0), Ok(&7));
    assert!(r.get(1).is_err());
}

#[test]
fn ring_zero_capacity_rejected() {
    assert!(matches!(
        RingBuffer::<i32>::new(0),
        Err(GuardError::ZeroCapacity)
    ));
}

#[test]
fn ring_wraparound_many_cycles() {
    let mut r: RingBuffer<u64> = RingBuffer::new(4).unwrap();
    for i in 0..1_000u64 {
        r.push(i);
        assert!(r.check_invariants());
        assert_eq!(r.newest(), Some(&i));
    }
    assert_eq!(r.to_vec(), vec![&996, &997, &998, &999]);
}

// ---- SortedList --------------------------------------------------

#[test]
fn sorted_insert_keeps_order_and_reports_index() {
    let mut s = SortedList::new();
    assert_eq!(s.insert(5), 0);
    assert_eq!(s.insert(1), 0);
    assert_eq!(s.insert(4), 1);
    assert_eq!(s.insert(1), 1); // after existing equal
    assert_eq!(s.as_slice(), &[1, 1, 4, 5]);
    assert!(s.check_invariants());
}

#[test]
fn sorted_queries() {
    let s = SortedList::from_unsorted(vec![9, 3, 7, 3, 1]);
    assert_eq!(s.as_slice(), &[1, 3, 3, 7, 9]);
    assert!(s.contains(&7));
    assert!(!s.contains(&8));
    assert_eq!(s.rank(&7), 3);
    assert_eq!(s.rank(&1), 0);
    assert_eq!(s.median(), Some(&3));
}

#[test]
fn sorted_pop_min_drains_in_order() {
    let mut s = SortedList::from_unsorted(vec![4, 2, 6]);
    assert_eq!(s.pop_min(), Some(2));
    assert_eq!(s.pop_min(), Some(4));
    assert_eq!(s.pop_min(), Some(6));
    assert_eq!(s.pop_min(), None);
    assert!(s.is_empty());
}

#[test]
fn budget_release_all_returns_held_budget() {
    let mut g = BudgetGuard::new(1_000);
    let a = g.reserve(300).unwrap();
    let _b = g.reserve(200).unwrap();
    g.spend(100).unwrap();
    assert_eq!(g.remaining(), 400);
    // Teardown releases both open reservations; spent is untouched.
    assert_eq!(g.release_all(), 500);
    assert_eq!(g.spent(), 100);
    assert_eq!(g.reserved(), 0);
    assert_eq!(g.open_reservations(), 0);
    assert_eq!(g.remaining(), 900);
    assert!(g.check_invariants());
    // Released ids stay retired, and a second release_all is a no-op.
    assert!(matches!(
        g.commit(a, 300),
        Err(GuardError::UnknownReservation { .. })
    ));
    assert_eq!(g.release_all(), 0);
    assert_eq!(g.remaining(), 900);
}

#[test]
fn ring_absurd_capacity_is_refused_not_a_panic() {
    // Regression: Vec::with_capacity(usize::MAX) panicked with
    // "capacity overflow" instead of returning a GuardError.
    assert!(matches!(
        RingBuffer::<u64>::new(usize::MAX),
        Err(GuardError::CapacityTooLarge { capacity: usize::MAX })
    ));
    let msg = GuardError::CapacityTooLarge { capacity: usize::MAX }.to_string();
    assert!(msg.contains("too large"), "unexpected message: {msg}");
    // A sane capacity still constructs normally.
    assert_eq!(RingBuffer::<u64>::new(4).unwrap().capacity(), 4);
}

#[test]
fn ring_iter_is_oldest_first_after_wraparound() {
    let mut r: RingBuffer<i32> = RingBuffer::new(3).unwrap();
    assert_eq!(r.iter().count(), 0);
    for v in [1, 2, 3, 4, 5] {
        r.push(v);
    }
    // After two evictions the logical order is 3, 4, 5 even though the
    // physical slots wrapped around.
    assert_eq!(r.iter().copied().collect::<Vec<_>>(), vec![3, 4, 5]);
    assert_eq!(r.iter().sum::<i32>(), 12);
    assert_eq!(r.iter().collect::<Vec<_>>(), r.to_vec());
    // Capacity 1: every push evicts, iter yields just the newest.
    let mut one: RingBuffer<i32> = RingBuffer::new(1).unwrap();
    assert_eq!(one.push(7), None);
    assert_eq!(one.push(8), Some(7));
    assert_eq!(one.iter().copied().collect::<Vec<_>>(), vec![8]);
    // Clear then reuse: head resets and iteration stays correct.
    r.clear();
    assert!(r.is_empty());
    r.push(9);
    assert_eq!(r.iter().copied().collect::<Vec<_>>(), vec![9]);
    assert!(r.check_invariants());
}

#[test]
fn reserve_all_is_atomic() {
    let mut g = BudgetGuard::new(1_000);
    let ids = g.reserve_all(&[300, 250, 100]).unwrap();
    assert_eq!(ids.len(), 3);
    assert_eq!(g.remaining(), 350);
    assert_eq!(g.reserved_for(ids[1]), Some(250));
    // One over-budget batch admits nothing, not even the part that fits.
    assert!(g.reserve_all(&[200, 200]).is_err());
    assert_eq!(g.remaining(), 350);
    assert_eq!(g.open_reservations(), 3);
    // Overflowing totals are refused as values, state unchanged.
    assert!(g.reserve_all(&[u64::MAX, 1]).is_err());
    assert_eq!(g.remaining(), 350);
    assert!(g.reserve_all(&[]).unwrap().is_empty());
    assert_eq!(g.reserved_for(ReservationId(999_999)), None);
    assert!(g.check_invariants());
}

#[test]
fn ring_pop_oldest_drains_in_order_after_wraparound() {
    let mut ring: RingBuffer<i32> = RingBuffer::new(3).unwrap();
    assert_eq!(ring.pop_oldest(), None);
    for v in [1, 2, 3, 4, 5] {
        ring.push(v);
    }
    assert_eq!(ring.pop_oldest(), Some(3));
    assert_eq!(ring.to_vec(), vec![&4, &5]);
    ring.push(6);
    assert_eq!(ring.pop_oldest(), Some(4));
    assert_eq!(ring.pop_oldest(), Some(5));
    assert_eq!(ring.pop_oldest(), Some(6));
    assert_eq!(ring.pop_oldest(), None);
    assert!(ring.is_empty());
    // Reuse after a full drain behaves like a fresh buffer.
    ring.push(7);
    assert_eq!(ring.oldest(), Some(&7));
    assert!(ring.check_invariants());
}

#[test]
fn sorted_count_of_and_remove_one_handle_duplicates() {
    let mut s = SortedList::from_unsorted(vec![5, 1, 4, 1, 3, 1]);
    assert_eq!(s.count_of(&1), 3);
    assert_eq!(s.count_of(&2), 0);
    assert!(s.remove_one(&1));
    assert_eq!(s.as_slice(), &[1, 1, 3, 4, 5]);
    assert!(s.remove_one(&5));
    assert!(!s.remove_one(&5));
    assert!(!s.remove_one(&99));
    assert_eq!(s.as_slice(), &[1, 1, 3, 4]);
    assert!(s.check_invariants());
}

#[test]
fn can_afford_agrees_with_reserve_admission() {
    let mut g = BudgetGuard::new(100);
    let held = g.reserve(70).unwrap();
    assert!(g.can_afford(0));
    assert!(g.can_afford(30));
    assert!(!g.can_afford(31));
    // The pre-check holds nothing: state is exactly as before.
    assert_eq!(g.remaining(), 30);
    assert_eq!(g.open_reservations(), 1);
    assert!(g.reserve(31).is_err());
    g.release(held).unwrap();
    assert!(g.can_afford(100));
    assert!(!g.can_afford(101));
}

#[test]
fn ring_pop_newest_undoes_last_push_after_wraparound() {
    let mut r: RingBuffer<i32> = RingBuffer::new(3).unwrap();
    assert_eq!(r.pop_newest(), None);
    for v in [1, 2, 3, 4] { r.push(v); } // holds [2, 3, 4]
    assert_eq!(r.pop_newest(), Some(4));
    assert_eq!(r.to_vec(), vec![&2, &3]);
    r.push(5); // reuses the freed slot, no eviction
    assert_eq!(r.to_vec(), vec![&2, &3, &5]);
    assert_eq!(r.pop_newest(), Some(5));
    assert_eq!(r.pop_newest(), Some(3));
    assert_eq!(r.pop_newest(), Some(2));
    assert_eq!(r.pop_newest(), None);
    assert!(r.is_empty() && r.check_invariants());
}

#[test]
fn sorted_percentile_nearest_rank() {
    let empty: SortedList<u64> = SortedList::new();
    assert_eq!(empty.percentile(95), None);
    let costs = SortedList::from_unsorted((1..=100u64).collect());
    assert_eq!(costs.percentile(0), Some(&1));
    assert_eq!(costs.percentile(50), Some(&50));
    assert_eq!(costs.percentile(95), Some(&95));
    assert_eq!(costs.percentile(100), Some(&100));
    assert_eq!(costs.percentile(101), None);
    // Small lists round the rank up, never past the maximum.
    let small = SortedList::from_unsorted(vec![30, 10, 20]);
    assert_eq!(small.percentile(1), Some(&10));
    assert_eq!(small.percentile(34), Some(&20));
    assert_eq!(small.percentile(99), Some(&30));
}

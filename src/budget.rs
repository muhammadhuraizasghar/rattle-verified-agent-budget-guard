//! Token/cost budget guard for agent loops.
//!
//! The invariants below are stated as Rattle `requires`/`ensures`
//! contracts in `rattle/src/lib.rt`; this module is the executable
//! Rust reference for exactly the same interface.
//!
//! Invariants (hold before and after every public call):
//!   I1  spent <= cap
//!   I2  reserved_total <= cap - spent        (never over-committed)
//!   I3  remaining == cap - spent - reserved_total
//!   I4  a refused operation leaves the state bit-for-bit unchanged

use crate::error::{GuardError, GuardResult};
use std::collections::BTreeMap;

/// Handle for an open reservation. Ids are issued monotonically and
/// are never reused, so a stale id can never alias a live reservation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ReservationId(pub u64);

#[derive(Debug, Clone)]
pub struct BudgetGuard {
    cap: u64,
    spent: u64,
    open: BTreeMap<u64, u64>, // id -> reserved amount
    reserved_total: u64,
    next_id: u64,
}

impl BudgetGuard {
    /// Rattle contract:
    ///   ensures { result.cap == cap && result.spent == 0
    ///             && result.remaining == cap }
    pub fn new(cap: u64) -> Self {
        BudgetGuard { cap, spent: 0, open: BTreeMap::new(), reserved_total: 0, next_id: 1 }
    }

    pub fn cap(&self) -> u64 { self.cap }
    pub fn spent(&self) -> u64 { self.spent }
    pub fn reserved(&self) -> u64 { self.reserved_total }
    pub fn open_reservations(&self) -> usize { self.open.len() }

    /// Rattle contract:
    ///   ensures { result == cap - spent - reserved && result <= cap }
    pub fn remaining(&self) -> u64 {
        // I1+I2 make both subtractions exact; no wrapping is possible.
        self.cap - self.spent - self.reserved_total
    }

    /// Reserve `amount` before a model/tool call whose cost is only
    /// known approximately in advance.
    ///
    /// Rattle contract:
    ///   ensures ok  { amount <= old remaining
    ///                 && new remaining == old remaining - amount }
    ///   ensures err { amount > old remaining
    ///                 && state unchanged }
    pub fn reserve(&mut self, amount: u64) -> GuardResult<ReservationId> {
        let remaining = self.remaining();
        if amount > remaining {
            return Err(GuardError::BudgetExceeded {
                requested: amount,
                remaining,
                cap: self.cap,
            });
        }
        // Ids are never reused: at the end of the u64 space, refuse
        // (state unchanged, I4) instead of overflowing the counter
        // and wrapping back to ids a caller may still hold.
        if self.next_id == u64::MAX {
            return Err(GuardError::ReservationIdsExhausted);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.open.insert(id, amount);
        self.reserved_total += amount;
        debug_assert!(self.check_invariants());
        Ok(ReservationId(id))
    }

    /// Reserve several amounts atomically: either every reservation
    /// is admitted or none is. Pipelined agent steps that must run
    /// together (plan + retrieve + generate) should not half-start
    /// and then discover the last step does not fit, leaving budget
    /// held by work that will never run. An empty batch succeeds
    /// with no ids; a batch whose total overflows `u64` or exceeds
    /// the remaining budget is refused with state unchanged (I4).
    ///
    /// Rattle contract:
    ///   ensures ok  { sum(amounts) <= old remaining
    ///                 && result.len == amounts.len
    ///                 && new remaining == old remaining - sum(amounts) }
    ///   ensures err { state unchanged }
    pub fn reserve_all(&mut self, amounts: &[u64]) -> GuardResult<Vec<ReservationId>> {
        let remaining = self.remaining();
        let mut total: u64 = 0;
        for &amount in amounts {
            total = match total.checked_add(amount) {
                Some(t) => t,
                None => {
                    return Err(GuardError::BudgetExceeded {
                        requested: u64::MAX,
                        remaining,
                        cap: self.cap,
                    })
                }
            };
        }
        if total > remaining {
            return Err(GuardError::BudgetExceeded { requested: total, remaining, cap: self.cap });
        }
        let mut ids = Vec::with_capacity(amounts.len());
        for &amount in amounts {
            // Cannot fail: the batch total was checked against the
            // remaining budget above.
            ids.push(self.reserve(amount).expect("batch total checked"));
        }
        debug_assert!(self.check_invariants());
        Ok(ids)
    }

    /// Amount held by an open reservation, for inspection and
    /// reporting; `None` when the id is not open.
    pub fn reserved_for(&self, id: ReservationId) -> Option<u64> {
        self.open.get(&id.0).copied()
    }

    /// Settle a reservation with the actual cost. The unused part of
    /// the reservation returns to the remaining budget.
    ///
    /// Rattle contract:
    ///   requires { reservation is open && actual <= reserved }
    ///   ensures  { new spent == old spent + actual
    ///              && new remaining == old remaining + (reserved - actual) }
    pub fn commit(&mut self, id: ReservationId, actual: u64) -> GuardResult<()> {
        let reserved = match self.open.get(&id.0) {
            Some(&r) => r,
            None => return Err(GuardError::UnknownReservation { id: id.0 }),
        };
        if actual > reserved {
            return Err(GuardError::CommitExceedsReservation {
                id: id.0,
                reserved,
                actual,
            });
        }
        self.open.remove(&id.0);
        self.reserved_total -= reserved;
        self.spent += actual;
        debug_assert!(self.check_invariants());
        Ok(())
    }

    /// Abandon a reservation (call failed / was cancelled). The full
    /// reserved amount returns to the remaining budget; spent is
    /// unchanged.
    pub fn release(&mut self, id: ReservationId) -> GuardResult<()> {
        match self.open.remove(&id.0) {
            Some(reserved) => {
                self.reserved_total -= reserved;
                debug_assert!(self.check_invariants());
                Ok(())
            }
            None => Err(GuardError::UnknownReservation { id: id.0 }),
        }
    }

    /// Release every open reservation at once, returning the total
    /// amount returned to the remaining budget. `spent` is unchanged.
    ///
    /// Intended for teardown: when an agent run is cancelled or the
    /// process is shutting down, open reservations would otherwise
    /// hold budget nobody will settle. Ids of released reservations
    /// stay retired; committing one afterwards is
    /// `UnknownReservation`, exactly as after a single `release`.
    ///
    /// Rattle contract:
    ///   ensures { result == old reserved
    ///             && new reserved == 0 && new spent == old spent
    ///             && new remaining == cap - spent }
    pub fn release_all(&mut self) -> u64 {
        let released = self.reserved_total;
        self.open.clear();
        self.reserved_total = 0;
        debug_assert!(self.check_invariants());
        released
    }

    /// One-shot spend without a reservation, for costs known exactly
    /// in advance. Equivalent to reserve+commit, atomically.
    pub fn spend(&mut self, amount: u64) -> GuardResult<()> {
        let id = self.reserve(amount)?;
        self.commit(id, amount)
    }

    /// True when `reserve(amount)` would be admitted on budget
    /// grounds, without reserving anything. Agent loops use this to
    /// choose between a cheaper model and stopping, instead of
    /// speculatively reserving and releasing. It is a snapshot, not
    /// a hold: another reservation admitted in between can still
    /// make the later `reserve` refuse.
    pub fn can_afford(&self, amount: u64) -> bool {
        amount <= self.remaining()
    }

    /// True when no further positive spend can be admitted.
    pub fn is_exhausted(&self) -> bool { self.remaining() == 0 }

    /// Machine-checkable form of I1-I3, used by tests and debug builds.
    pub fn check_invariants(&self) -> bool {
        let open_sum: u64 = self.open.values().sum();
        self.spent <= self.cap
            && self.reserved_total == open_sum
            && self.spent + self.reserved_total <= self.cap
            && self.remaining() == self.cap - self.spent - self.reserved_total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reservation_id_exhaustion_refuses_instead_of_wrapping() {
        let mut guard = BudgetGuard::new(100);
        guard.next_id = u64::MAX;
        assert_eq!(guard.reserve(1), Err(GuardError::ReservationIdsExhausted));
        assert_eq!(guard.remaining(), 100);
        assert_eq!(guard.open_reservations(), 0);
        assert!(guard.check_invariants());
    }
}

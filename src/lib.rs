//! Contract-specified building blocks for agent loops.
//!
//! Each module states its invariants twice: as Rattle
//! `requires`/`ensures` contracts in `rattle/src/lib.rt` (the
//! specification, meant to be proved) and as executable Rust here
//! (the reference implementation, meant to be run today).
//!
//! - [`BudgetGuard`]: token/cost budget that can never go negative
//!   or be over-committed by concurrent reservations.
//! - [`RingBuffer`]: fixed-capacity recent-event history with
//!   oldest-first, bounds-checked access.
//! - [`SortedList`]: always-sorted list with rank and median queries.
//!
//! # Example
//!
//! ```
//! use rattle_verified_agent_budget_guard::BudgetGuard;
//!
//! let mut guard = BudgetGuard::new(1_000);
//! let reservation = guard.reserve(400).unwrap(); // estimate
//! guard.commit(reservation, 350).unwrap();       // actual cost
//! assert_eq!(guard.spent(), 350);
//! assert_eq!(guard.remaining(), 650);
//! assert!(guard.spend(651).is_err());            // refused, unchanged
//! assert_eq!(guard.remaining(), 650);
//! ```

pub mod budget;
pub mod error;
pub mod ring_buffer;
pub mod sorted;

pub use budget::{BudgetGuard, ReservationId};
pub use error::{GuardError, GuardResult};
pub use ring_buffer::RingBuffer;
pub use sorted::SortedList;

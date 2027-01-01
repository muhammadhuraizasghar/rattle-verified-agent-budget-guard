use std::fmt;

/// Every way a guarded operation can be refused.
///
/// Refusals are values, not panics: an agent loop that hits its budget
/// must be able to stop cleanly and report why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GuardError {
    /// A reservation would exceed the remaining budget.
    /// Contract: state is unchanged when this is returned.
    BudgetExceeded {
        requested: u64,
        remaining: u64,
        cap: u64,
    },
    /// A commit/release named a reservation id that is not open.
    UnknownReservation { id: u64 },
    /// A commit tried to settle more than was reserved.
    CommitExceedsReservation { id: u64, reserved: u64, actual: u64 },
    /// Zero-capacity structures are rejected at construction time.
    ZeroCapacity,
    /// Capacity so large the backing storage cannot be allocated.
    /// Returned as a value instead of panicking in the allocator,
    /// keeping the "refusals are values, never panics" rule.
    CapacityTooLarge { capacity: usize },
    /// The monotonic reservation id space is exhausted. Ids are
    /// never reused, so the guard refuses rather than wrapping
    /// around and aliasing a retired id.
    ReservationIdsExhausted,
    /// Index access outside the stored range.
    OutOfBounds { index: usize, len: usize },
}

impl fmt::Display for GuardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            GuardError::BudgetExceeded { requested, remaining, cap } => write!(
                f,
                "budget exceeded: requested {requested} with {remaining} remaining of cap {cap}"
            ),
            GuardError::UnknownReservation { id } => {
                write!(f, "unknown reservation id {id}")
            }
            GuardError::CommitExceedsReservation { id, reserved, actual } => write!(
                f,
                "commit of {actual} exceeds reservation {id} of {reserved}"
            ),
            GuardError::ZeroCapacity => write!(f, "capacity must be at least 1"),
            GuardError::CapacityTooLarge { capacity } => {
                write!(f, "capacity {capacity} is too large to allocate")
            }
            GuardError::ReservationIdsExhausted => {
                write!(f, "reservation id space exhausted; ids are never reused")
            }
            GuardError::OutOfBounds { index, len } => {
                write!(f, "index {index} out of bounds for length {len}")
            }
        }
    }
}

impl std::error::Error for GuardError {}

pub type GuardResult<T> = Result<T, GuardError>;

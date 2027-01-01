//! Fixed-capacity ring buffer for recent agent events/traces.
//!
//! Invariants (Rattle contracts in `rattle/src/lib.rt`):
//!   I1  len <= capacity
//!   I2  get(i) is Some exactly when i < len, oldest first
//!   I3  push on a full buffer evicts the oldest element and
//!       reports it; len stays == capacity

use crate::error::{GuardError, GuardResult};

#[derive(Debug, Clone)]
pub struct RingBuffer<T> {
    slots: Vec<Option<T>>,
    head: usize, // index of oldest element
    len: usize,
}

impl<T> RingBuffer<T> {
    /// Rattle contract:
    ///   requires { capacity > 0 }
    ///   ensures  { result.len == 0 && result.capacity == capacity }
    pub fn new(capacity: usize) -> GuardResult<Self> {
        if capacity == 0 {
            return Err(GuardError::ZeroCapacity);
        }
        // Fallible allocation: Vec::with_capacity panics on absurd
        // capacities (e.g. usize::MAX from a bad config value), which
        // would break the crate-wide rule that refusals are values.
        let mut slots: Vec<Option<T>> = Vec::new();
        slots
            .try_reserve_exact(capacity)
            .map_err(|_| GuardError::CapacityTooLarge { capacity })?;
        slots.resize_with(capacity, || None);
        Ok(RingBuffer { slots, head: 0, len: 0 })
    }

    pub fn capacity(&self) -> usize { self.slots.len() }
    pub fn len(&self) -> usize { self.len }
    pub fn is_empty(&self) -> bool { self.len == 0 }
    pub fn is_full(&self) -> bool { self.len == self.capacity() }

    fn slot(&self, index: usize) -> usize {
        (self.head + index) % self.capacity()
    }

    /// Append `value`; returns the evicted oldest value when full.
    ///
    /// Rattle contract:
    ///   ensures { new len == min (old len + 1) capacity
    ///             && get (new len - 1) == value }
    pub fn push(&mut self, value: T) -> Option<T> {
        if self.is_full() {
            let idx = self.head;
            let evicted = self.slots[idx].replace(value);
            self.head = (self.head + 1) % self.capacity();
            evicted
        } else {
            let idx = self.slot(self.len);
            self.slots[idx] = Some(value);
            self.len += 1;
            None
        }
    }

    /// Oldest-first indexing. This is the accessor whose Rattle
    /// version needs no bounds check: the caller proves
    /// `index < len` from the contract.
    ///
    /// Rattle contract:
    ///   requires { index < len }
    ///   ensures  { result is the index-th oldest element }
    pub fn get(&self, index: usize) -> GuardResult<&T> {
        if index >= self.len {
            return Err(GuardError::OutOfBounds { index, len: self.len });
        }
        Ok(self.slots[self.slot(index)].as_ref().expect("I2: slot within len is filled"))
    }

    pub fn oldest(&self) -> Option<&T> {
        if self.is_empty() { None } else { self.get(0).ok() }
    }

    pub fn newest(&self) -> Option<&T> {
        if self.is_empty() { None } else { self.get(self.len - 1).ok() }
    }

    /// Iterate oldest-first without allocating. Prefer this over
    /// `to_vec` when scanning recent events (for example summing the
    /// last N step costs) on every agent step.
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        (0..self.len).map(move |i| self.get(i).expect("i < len"))
    }

    /// Snapshot oldest-first. O(len); the buffer itself is unchanged.
    pub fn to_vec(&self) -> Vec<&T> {
        self.iter().collect()
    }

    /// Remove and return the oldest element, if any. For consumers
    /// that drain recent events in order (flush traces to disk,
    /// feed a summarizer) instead of only peeking at them. The
    /// remaining elements keep oldest-first order; `len` drops by
    /// one and the freed slot is reused by later pushes.
    ///
    /// Rattle contract:
    ///   ensures { result == old oldest && new len == old len - 1 }
    pub fn pop_oldest(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let value = self.slots[self.head].take();
        self.head = (self.head + 1) % self.capacity();
        self.len -= 1;
        if self.len == 0 {
            self.head = 0;
        }
        debug_assert!(self.check_invariants());
        value
    }

    /// Remove and return the newest element, if any. The undo path
    /// for a step that was recorded and then rolled back: the
    /// remaining elements keep oldest-first order, and the freed
    /// slot is where the next push lands.
    ///
    /// Rattle contract:
    ///   ensures { result == old newest && new len == old len - 1 }
    pub fn pop_newest(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }
        let idx = self.slot(self.len - 1);
        let value = self.slots[idx].take();
        self.len -= 1;
        if self.len == 0 {
            self.head = 0;
        }
        debug_assert!(self.check_invariants());
        value
    }

    pub fn clear(&mut self) {
        for slot in self.slots.iter_mut() {
            *slot = None;
        }
        self.head = 0;
        self.len = 0;
    }

    pub fn check_invariants(&self) -> bool {
        self.len <= self.capacity()
            && (0..self.len).all(|i| self.slots[self.slot(i)].is_some())
    }
}

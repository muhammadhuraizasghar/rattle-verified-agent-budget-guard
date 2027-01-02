//! Sorted insertion list, e.g. agent steps ranked by cost or score.
//!
//! Invariants (Rattle contracts in `rattle/src/lib.rt`):
//!   I1  elements are in non-decreasing order at all times
//!   I2  insert returns the index where the value landed, and every
//!       element before it is <= value, every element after >= value
//!   I3  contains(x) agrees with binary search over the same order

#[derive(Debug, Clone, Default)]
pub struct SortedList<T: Ord> {
    items: Vec<T>,
}

impl<T: Ord> SortedList<T> {
    pub fn new() -> Self { SortedList { items: Vec::new() } }

    /// Build from unsorted input in O(n log n).
    pub fn from_unsorted(mut items: Vec<T>) -> Self {
        items.sort();
        SortedList { items }
    }

    pub fn len(&self) -> usize { self.items.len() }
    pub fn is_empty(&self) -> bool { self.items.is_empty() }
    pub fn as_slice(&self) -> &[T] { &self.items }

    /// Insert keeping I1; duplicates land after existing equals
    /// (stable for equal keys). Returns the insertion index.
    ///
    /// Rattle contract:
    ///   ensures { sorted result
    ///             && (i < result_index -> items[i] <= value)
    ///             && (i > result_index -> items[i] >= value) }
    pub fn insert(&mut self, value: T) -> usize {
        let idx = self.items.partition_point(|x| x <= &value);
        self.items.insert(idx, value);
        debug_assert!(self.check_invariants());
        idx
    }

    pub fn contains(&self, value: &T) -> bool {
        self.items.binary_search(value).is_ok()
    }

    /// Number of elements strictly below `value` (rank query).
    pub fn rank(&self, value: &T) -> usize {
        self.items.partition_point(|x| x < value)
    }

    /// Median element, if any. O(1) because of I1.
    pub fn median(&self) -> Option<&T> {
        if self.items.is_empty() {
            None
        } else {
            Some(&self.items[self.items.len() / 2])
        }
    }

    /// Nearest-rank percentile: the smallest element such that at
    /// least `pct` percent of elements are `<=` it. `percentile(0)`
    /// is the minimum, `percentile(100)` the maximum, and
    /// `percentile(50)` the lower median. Returns `None` for an
    /// empty list or `pct > 100` instead of guessing. O(1) by I1;
    /// this is the p95 step-cost query an agent loop budgets from.
    pub fn percentile(&self, pct: u8) -> Option<&T> {
        if self.items.is_empty() || pct > 100 {
            return None;
        }
        // ceil(pct/100 * len), at least 1, as a 1-based rank.
        let rank = ((pct as usize * self.items.len()).div_ceil(100)).max(1);
        Some(&self.items[rank - 1])
    }

    /// How many elements equal `value`. O(log n) via the two
    /// partition points, so duplicate-heavy cost lists stay cheap.
    pub fn count_of(&self, value: &T) -> usize {
        let lo = self.items.partition_point(|x| x < value);
        let hi = self.items.partition_point(|x| x <= value);
        hi - lo
    }

    /// Remove one occurrence of `value`, returning whether one was
    /// present. Needed when a recorded step cost is corrected or a
    /// reservation settles below its estimate and the estimate must
    /// leave the ranking; order of the rest is preserved (I1).
    pub fn remove_one(&mut self, value: &T) -> bool {
        match self.items.binary_search(value) {
            Ok(idx) => {
                self.items.remove(idx);
                debug_assert!(self.check_invariants());
                true
            }
            Err(_) => false,
        }
    }

    /// Remove and return the smallest element, if any.
    pub fn pop_min(&mut self) -> Option<T> {
        if self.items.is_empty() {
            None
        } else {
            Some(self.items.remove(0))
        }
    }

    pub fn check_invariants(&self) -> bool {
        self.items.windows(2).all(|w| w[0] <= w[1])
    }
}

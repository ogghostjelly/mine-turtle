use std::collections::{HashMap, hash_map::Entry};

use crate::num::Number;

/// HashSet but stores the sum of two numbers.
#[derive(Debug)]
pub struct SumSet(HashMap<Number, u8>);

impl SumSet {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    /// Insert the sum of two numbers into the set.
    pub fn insert(&mut self, k0: Number, k1: Number) {
        match self.0.entry(k0 + k1) {
            Entry::Occupied(mut entry) => *entry.get_mut() += 1,
            Entry::Vacant(entry) => _ = entry.insert(1),
        }
    }

    /// Remove the sum of two numbers from the set.
    pub fn remove(&mut self, k0: Number, k1: Number) -> bool {
        match self.0.entry(k0 + k1) {
            Entry::Occupied(mut entry) => {
                let ptr = entry.get_mut();
                *ptr -= 1;
                if *ptr == 0 {
                    entry.remove();
                }
                true
            }
            Entry::Vacant(_) => false,
        }
    }

    /// Check if the set contains a sum.
    pub fn contains(&mut self, k: &Number) -> bool {
        self.0.contains_key(k)
    }
}

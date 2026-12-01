use thruput_sdk::storage::Value;
use thruput_sdk::*;

#[contract_exception]
pub enum IncrementError {
    Overflow = 1,
}

#[derive(Debug)]
#[thruput_sdk::storage]
pub struct IncrementContract {
    count: Value<u32>,
}

#[contract(throws = IncrementError)]
impl IncrementContract {
    /// Increment increments an internal counter, and returns the value.
    pub fn increment(&mut self) -> u32 {
        // Get the current count. If no value is set, assume 0.
        let count = self.count.try_get().none_if_missing().unwrap_or(0);
        debug_log!("count: {}", count);

        // Increment the count. Release guest builds do not check overflow,
        // so check it here.
        let count = count
            .checked_add(1)
            .unwrap_or_else(|| throw(IncrementError::Overflow));

        // Save the count. The exclusive write lets only one transaction in a
        // block change the count, so each call returns a different value.
        self.count.set_exclusive(&count);

        // Return the count to the caller.
        count
    }
}

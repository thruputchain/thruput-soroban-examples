use thruput_sdk::storage::Value;
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    LimitReached = 1,
}

const MAX: u32 = 5;

#[derive(Debug)]
#[thruput_sdk::storage]
pub struct IncrementContract {
    count: Value<u32>,
}

#[contract(throws = Error)]
impl IncrementContract {
    /// Increment increments an internal counter, and returns the value. Throws
    /// if the value is attempted to be incremented past 5.
    pub fn increment(&mut self) -> u32 {
        // Get the current count. If no value is set, assume 0.
        let count = self.count.try_get().none_if_missing().unwrap_or(0);
        debug_log!("count: {}", count);

        // Increment the count. The stored count is at most MAX, so this
        // cannot overflow.
        let count = count + 1;

        // Throw an error if the max is exceeded. The throw aborts the call,
        // so the count is not saved.
        if count > MAX {
            throw(Error::LimitReached);
        }

        // Save the count. The exclusive write lets only one transaction in a
        // block change the count, so each call returns a different value.
        self.count.set_exclusive(&count);

        // Return the count to the caller.
        count
    }
}

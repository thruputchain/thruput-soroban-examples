use thruput_sdk::storage::{Map, Value};
use thruput_sdk::*;

#[derive(Debug)]
#[thruput_sdk::storage]
pub struct IncrementContract {
    /// A counter for each user. Each key is a separate storage location, so
    /// different users never conflict.
    counters: Map<ContractAddress, Value<u32>>,
}

#[contract]
impl IncrementContract {
    /// Increment increments a counter for the caller, and returns the value.
    pub fn increment(&mut self, value: u32) -> u32 {
        // The caller is the user. A caller can change only its own counter,
        // so the method needs no `user` argument and no authorization check.
        let user = get_caller();

        // Get the current count for the user. If no value is set, assume 0.
        let count = self
            .counters
            .at(&user)
            .try_get()
            .none_if_missing()
            .unwrap_or(0);

        // Increment the count. Release guest builds do not check overflow,
        // so `checked_add` and `unwrap` panic on overflow, as `+=` does in
        // Soroban.
        let count = count.checked_add(value).unwrap();

        // Save the count. The exclusive write lets only one transaction in a
        // block change this user's count, so no increment is lost.
        self.counters.at_mut_exclusive(&user).set(&count);

        // Return the count to the caller.
        count
    }
}

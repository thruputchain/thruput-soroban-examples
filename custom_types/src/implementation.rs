use thruput_sdk::storage::Value;
use thruput_sdk::*;

#[contract_type]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    pub count: u32,
    pub last_incr: u32,
}

#[contract_exception]
pub enum IncrementError {
    Overflow = 1,
}

#[derive(Debug)]
#[thruput_sdk::storage]
pub struct IncrementContract {
    state: Value<State>,
}

#[contract(throws = IncrementError)]
impl IncrementContract {
    /// Increment increments an internal counter, and returns the value.
    pub fn increment(&mut self, incr: u32) -> u32 {
        // Get the current count.
        let mut state = self.get_state();

        // Increment the count. Release guest builds do not check overflow,
        // so check it here.
        state.count = state
            .count
            .checked_add(incr)
            .unwrap_or_else(|| throw(IncrementError::Overflow));
        state.last_incr = incr;

        // Save the count. The exclusive write lets only one transaction in a
        // block change the state, so no increment is lost.
        self.state.set_exclusive(&state);

        // Return the count to the caller.
        state.count
    }

    /// Return the current state.
    #[contract(effect = "readOnly")]
    pub fn get_state(&self) -> State {
        // If no value is set, assume 0.
        self.state.try_get().none_if_missing().unwrap_or(State {
            count: 0,
            last_incr: 0,
        })
    }
}

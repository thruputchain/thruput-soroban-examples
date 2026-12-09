use thruput_sdk::storage::Value;
use thruput_sdk::*;

#[derive(Debug)]
#[thruput_sdk::storage]
pub struct Pause {
    paused: Value<bool>,
}

#[contract]
impl Pause {
    #[contract(effect = "readOnly")]
    pub fn paused(&self) -> bool {
        // If no value is set, the contract is not paused.
        self.paused.try_get().none_if_missing().unwrap_or_default()
    }

    // Anyone can call `set`, as in the Soroban example. A real contract would
    // allow only an admin.
    pub fn set(&mut self, paused: bool) {
        self.paused.set(&paused);
    }
}

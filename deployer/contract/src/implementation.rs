use thruput_sdk::storage::Value;
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    AlreadyInitialized = 1,
}

#[derive(Debug)]
#[thruput_sdk::storage]
pub struct Contract {
    value: Value<u32>,
}

#[contract(throws = Error)]
impl Contract {
    /// Stores the value. The deployer calls this in the transaction that
    /// deploys the contract. A second call throws.
    pub fn initialize(&mut self, value: u32) {
        ensure(
            self.value.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );
        self.value.set_exclusive(&value);
    }

    #[contract(effect = "readOnly")]
    pub fn value(&self) -> u32 {
        self.value.get()
    }
}

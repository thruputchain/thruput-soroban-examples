use thruput_sdk::storage::Value;
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    Paused = 1,
    AlreadyInitialized = 2,
}

/// The one method this contract calls on the pause contract. The interface
/// name and version match the pause contract's, so the generated
/// `PauseClient` calls its `paused` method. This contract does not depend on
/// the pause contract's crate.
#[contract(interface = "Pause", version = "0.1.0", client = PauseClient)]
pub trait Pause {
    fn paused(&self) -> bool;
}

// `Address` implements `Debug` on hosts only, so a guest build does not
// format addresses.
#[cfg_attr(not(target_arch = "riscv32"), derive(Debug))]
#[thruput_sdk::storage]
pub struct IncrementContract {
    pause: Value<Address<PauseClient>>,
    count: Value<u32>,
}

#[contract(throws = Error)]
impl IncrementContract {
    /// Stores the pause contract. Deploy and initialize in one transaction
    /// (`thruput deploy --init initialize`). A second call throws.
    pub fn initialize(&mut self, pause: &Address<PauseClient>) {
        ensure(
            self.pause.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );
        self.pause.set_exclusive(pause);
    }

    /// Increment increments an internal counter, and returns the value.
    pub fn increment(&mut self) -> u32 {
        if self.pause.get().client().paused() {
            throw(Error::Paused);
        }

        // Get the current count. If no value is set, assume 0.
        let count = self.count.try_get().none_if_missing().unwrap_or(0);

        // Increment the count. Release guest builds do not check overflow,
        // so `checked_add` and `unwrap` panic on overflow, as `+=` does in
        // Soroban.
        let count = count.checked_add(1).unwrap();

        // Save the count. The exclusive write lets only one transaction in a
        // block change the count, so each call returns a different value.
        self.count.set_exclusive(&count);

        // Return the count to the caller.
        count
    }
}

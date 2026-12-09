#![cfg_attr(not(feature = "dev"), no_std)]

thruput_sdk::declare_mock_contract!();

mod implementation;

pub use implementation::IncrementContract;
pub use implementation::IncrementContractClient;
pub use implementation::IncrementError;
pub use implementation::IncrementEvent;

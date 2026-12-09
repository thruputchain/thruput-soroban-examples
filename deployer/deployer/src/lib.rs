#![cfg_attr(not(feature = "dev"), no_std)]

thruput_sdk::declare_mock_contract!();

mod implementation;

pub use implementation::Deployer;
pub use implementation::DeployerClient;
pub use implementation::Error;

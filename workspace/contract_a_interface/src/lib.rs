#![cfg_attr(not(feature = "dev"), no_std)]

use thruput_sdk::*;

#[contract(client = ContractAClient)]
pub trait ContractAInterface {
    fn add(x: u32, y: u32) -> u32;
}

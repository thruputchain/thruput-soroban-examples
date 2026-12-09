use contract_a_interface::ContractAInterface;
use thruput_sdk::*;

pub struct ContractA;

#[contract]
impl ContractAInterface for ContractA {
    fn add(x: u32, y: u32) -> u32 {
        x.checked_add(y).expect("no overflow")
    }
}

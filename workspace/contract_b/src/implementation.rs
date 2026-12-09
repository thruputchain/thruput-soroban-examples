use contract_a_interface::ContractAClient;
use thruput_sdk::*;

pub struct ContractB;

#[contract]
impl ContractB {
    pub fn add_with(contract: &Address<ContractAClient>, x: u32, y: u32) -> u32 {
        contract.client().add(x, y)
    }
}

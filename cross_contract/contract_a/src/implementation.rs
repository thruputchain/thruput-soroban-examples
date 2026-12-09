use thruput_sdk::*;

pub struct ContractA;

#[contract]
impl ContractA {
    pub fn add(x: u32, y: u32) -> u32 {
        x.checked_add(y).expect("no overflow")
    }
}

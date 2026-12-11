use thruput_sdk::*;

pub struct ContractA;

#[contract]
impl ContractA {
    #[contract(effect = "readOnly")]
    pub fn add(x: u32, y: u32) -> u32 {
        x.checked_add(y).expect("no overflow")
    }
}

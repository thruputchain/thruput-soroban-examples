mod common;

use alloc_contract::register_mock_contract;
use thruput_sdk::*;

#[test]
fn test() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::sums(&env, contract.as_hash());
}

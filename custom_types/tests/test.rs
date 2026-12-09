mod common;

use custom_types::register_mock_contract;
use thruput_sdk::*;

#[test]
fn test() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::increments_and_stores_state(&env, contract.as_hash());
}

#[test]
fn test_overflow() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::rejects_overflow(&env, contract.as_hash());
}

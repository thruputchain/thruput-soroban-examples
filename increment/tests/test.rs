mod common;

use increment::register_mock_contract;
use thruput_sdk::*;

#[test]
fn test() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::increments(&env, contract.as_hash());
}

#[test]
fn test_one_increment_per_block() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::allows_one_increment_per_block(&env, contract.as_hash());
}

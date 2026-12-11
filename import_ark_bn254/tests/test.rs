mod common;

use import_ark_bn254::register_mock_contract;
use thruput_sdk::*;

#[test]
fn test_deploy() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::initializes(&env, contract.as_hash());
}

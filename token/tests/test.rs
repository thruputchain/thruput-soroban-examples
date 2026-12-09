mod common;

use thruput_sdk::*;
use token::register_mock_contract;

#[test]
fn test_deploy() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::initializes(&env, contract.as_hash());
}

mod common;

use errors::register_mock_contract;
use thruput_sdk::*;

#[test]
fn test() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::catches_limit_reached(&env, contract.as_hash());
}

#[test]
fn test_panic() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::aborts_with_limit_reached(&env, contract.as_hash());
}

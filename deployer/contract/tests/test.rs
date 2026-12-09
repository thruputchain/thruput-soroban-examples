mod common;

use deployer_test_contract::register_mock_contract;
use thruput_sdk::*;

#[test]
fn test() {
    let env = TestEnvironment::no_cost();
    let hash = ContractHash::of_mock(&register_mock_contract(&env));
    common::initializes_once(&env, hash);
}

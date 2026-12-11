mod common;

use multisig_1_of_n_account::register_mock_contract;
use thruput_sdk::*;

#[test]
fn test_deploy() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::initializes(&env, contract.as_hash());
}

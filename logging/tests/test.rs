mod common;

use logging::register_mock_contract;
use thruput_sdk::*;

#[test]
fn test() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::logs_hello(&env, contract.as_hash());
}

mod common;

use hello_world::register_mock_contract;
use thruput_sdk::*;

#[test]
fn test() {
    let env = TestEnvironment::no_cost();
    let contract = register_mock_contract(&env);
    common::says_hello(&env, contract.as_hash());
}

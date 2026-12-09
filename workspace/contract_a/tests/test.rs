mod common;

use contract_a::register_mock_contract;
use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let hash = *register_mock_contract(&env).as_hash();
    (env, hash)
}

#[test]
fn test_add() {
    let (env, hash) = setup();
    common::adds(&env, &hash);
}

#[test]
fn test_overflow() {
    let (env, hash) = setup();
    common::panics_on_overflow(&env, &hash);
}

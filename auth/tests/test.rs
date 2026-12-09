mod common;

use auth::register_mock_contract;
use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let hash = *register_mock_contract(&env).as_hash();
    (env, hash)
}

#[test]
fn test() {
    let (env, hash) = setup();
    common::counts_for_each_caller(&env, &hash);
}

#[test]
fn test_same_block() {
    let (env, hash) = setup();
    common::users_do_not_conflict(&env, &hash);
}

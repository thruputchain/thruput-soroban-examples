mod common;

use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let mint_lock = *mint_lock::register_mock_contract(&env).as_hash();
    let token = *token::register_mock_contract(&env).as_hash();
    (env, mint_lock, token)
}

#[test]
fn test() {
    let (env, mint_lock, token) = setup();
    common::mints_within_limit(&env, mint_lock, token);
}

#[test]
fn test_disallow_negative() {
    let (env, mint_lock, token) = setup();
    common::refuses_negative_amounts(&env, mint_lock, token);
}

#[test]
fn test_roles_and_limits() {
    let (env, mint_lock, token) = setup();
    common::enforces_roles_and_limits(&env, mint_lock, token);
}

#[test]
fn test_same_block_mints() {
    let (env, mint_lock, token) = setup();
    common::same_block_mints_merge_within_the_limit(&env, mint_lock, token);
}

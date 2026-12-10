mod common;

use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let distribution = *merkle_distribution::register_mock_contract(&env).as_hash();
    let token = *token::register_mock_contract(&env).as_hash();
    (env, distribution, token)
}

#[test]
fn test_valid_claim() {
    let (env, distribution, token) = setup();
    common::valid_claim(&env, distribution, token);
}

#[test]
fn test_double_claim() {
    let (env, distribution, token) = setup();
    common::double_claim(&env, distribution, token);
}

#[test]
fn test_bad_claim() {
    let (env, distribution, token) = setup();
    common::bad_claim(&env, distribution, token);
}

#[test]
fn test_funding_needs_allowance() {
    let (env, distribution, token) = setup();
    common::funding_needs_an_allowance(&env, distribution, token);
}

#[test]
fn test_same_block_claims() {
    let (env, distribution, token) = setup();
    common::same_block_claims(&env, distribution, token);
}

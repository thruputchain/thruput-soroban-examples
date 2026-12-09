mod common;

use thruput_sdk::*;
use token::register_mock_contract;

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let hash = *register_mock_contract(&env).as_hash();
    (env, hash)
}

#[test]
fn test() {
    let (env, hash) = setup();
    common::token_flow(&env, &hash);
}

#[test]
fn test_admin_and_minter() {
    let (env, hash) = setup();
    common::admin_and_minter_roles(&env, &hash);
}

#[test]
fn test_burn() {
    let (env, hash) = setup();
    common::burns(&env, &hash);
}

#[test]
fn transfer_insufficient_balance() {
    let (env, hash) = setup();
    common::refuses_insufficient_balance(&env, &hash);
}

#[test]
fn transfer_from_insufficient_allowance() {
    let (env, hash) = setup();
    common::refuses_insufficient_allowance(&env, &hash);
}

#[test]
fn decimal_is_over_eighteen() {
    let (env, hash) = setup();
    common::refuses_more_than_eighteen_decimals(&env, &hash);
}

#[test]
fn test_zero_allowance() {
    let (env, hash) = setup();
    common::zero_transfer_from_needs_no_allowance(&env, &hash);
}

#[test]
fn test_allowance_expires() {
    let (env, hash) = setup();
    common::allowance_expires(&env, &hash);
}

#[test]
fn test_erc20_conformance() {
    let (env, hash) = setup();
    common::passes_erc20_conformance(&env, &hash);
}

#[test]
fn test_open_policy_only() {
    let (env, hash) = setup();
    common::refuses_issuer_policy(&env, &hash);
}

mod common;

use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let timelock = *timelock::register_mock_contract(&env).as_hash();
    let token = *token::register_mock_contract(&env).as_hash();
    (env, timelock, token)
}

#[test]
fn test_deposit_and_claim() {
    let (env, timelock, token) = setup();
    common::deposit_and_claim(&env, timelock, token);
}

#[test]
fn test_double_deposit_not_possible() {
    let (env, timelock, token) = setup();
    common::refuses_second_deposit(&env, timelock, token);
}

#[test]
fn test_unauthorized_claim_not_possible() {
    let (env, timelock, token) = setup();
    common::refuses_claim_by_another_caller(&env, timelock, token);
}

#[test]
fn test_out_of_time_bound_claim_not_possible() {
    let (env, timelock, token) = setup();
    common::refuses_claim_outside_time_bound(&env, timelock, token);
}

#[test]
fn test_double_claim_not_possible() {
    let (env, timelock, token) = setup();
    common::refuses_second_claim(&env, timelock, token);
}

#[test]
fn test_deposit_after_claim_not_possible() {
    let (env, timelock, token) = setup();
    common::refuses_deposit_after_claim(&env, timelock, token);
}

#[test]
fn test_deposit_needs_the_callers_allowance() {
    let (env, timelock, token) = setup();
    common::deposit_spends_only_the_callers_tokens(&env, timelock, token);
}

#[test]
fn test_one_claim_per_block() {
    let (env, timelock, token) = setup();
    common::one_claim_per_block(&env, timelock, token);
}

mod common;

use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let pool = *liquidity_pool::register_mock_contract(&env).as_hash();
    let token = *token::register_mock_contract(&env).as_hash();
    (env, pool, token)
}

#[test]
fn test() {
    let (env, pool, token) = setup();
    common::deposits_swaps_and_withdraws(&env, pool, token);
}

#[test]
fn deposit_amount_zero_should_panic() {
    let (env, pool, token) = setup();
    common::refuses_zero_deposit(&env, pool, token);
}

#[test]
fn swap_reserve_one_nonzero_other_zero() {
    let (env, pool, token) = setup();
    common::refuses_swap_from_empty_pool(&env, pool, token);
}

#[test]
fn test_withdraw_needs_shares() {
    let (env, pool, token) = setup();
    common::refuses_withdrawal_without_shares(&env, pool, token);
}

#[test]
fn test_one_pool_change_per_block() {
    let (env, pool, token) = setup();
    common::one_pool_change_per_block(&env, pool, token);
}

#[test]
fn test_overflowing_deposit() {
    let (env, pool, token) = setup();
    common::refuses_deposit_that_overflows(&env, pool, token);
}

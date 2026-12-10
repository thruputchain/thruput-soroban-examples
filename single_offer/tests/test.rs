mod common;

use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let offer = *single_offer::register_mock_contract(&env).as_hash();
    let token = *token::register_mock_contract(&env).as_hash();
    (env, offer, token)
}

#[test]
fn test() {
    let (env, offer, token) = setup();
    common::trades(&env, offer, token);
}

#[test]
fn test_seller_and_prices() {
    let (env, offer, token) = setup();
    common::enforces_seller_and_prices(&env, offer, token);
}

#[test]
fn test_same_block_trades() {
    let (env, offer, token) = setup();
    common::same_block_trades_merge(&env, offer, token);
}

#[test]
fn test_price_update_applies_next_block() {
    let (env, offer, token) = setup();
    common::price_update_applies_from_the_next_block(&env, offer, token);
}

#[test]
fn test_trade_overflow() {
    let (env, offer, token) = setup();
    common::refuses_trade_that_overflows(&env, offer, token);
}

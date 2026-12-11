mod common;

use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let swap = *atomic_swap::register_mock_contract(&env).as_hash();
    let token = *token::register_mock_contract(&env).as_hash();
    (env, swap, token)
}

#[test]
fn test_atomic_swap() {
    let (env, swap, token) = setup();
    common::swaps(&env, swap, token);
}

#[test]
fn test_another_key() {
    let (env, swap, token) = setup();
    common::refuses_another_key(&env, swap, token);
}

#[test]
fn test_unregistered_party() {
    let (env, swap, token) = setup();
    common::refuses_unregistered_party(&env, swap, token);
}

#[test]
fn test_unmatched_orders() {
    let (env, swap, token) = setup();
    common::refuses_unmatched_orders(&env, swap, token);
}

#[test]
fn test_order_fills_once() {
    let (env, swap, token) = setup();
    common::fills_an_order_once(&env, swap, token);
}

#[test]
fn test_same_block_swaps() {
    let (env, swap, token) = setup();
    common::same_block_swaps(&env, swap, token);
}

#[test]
fn test_prune() {
    let (env, swap, token) = setup();
    common::prunes_expired_orders(&env, swap, token);
}

#[test]
fn test_nonces_are_per_party() {
    let (env, swap, token) = setup();
    common::nonces_are_per_party(&env, swap, token);
}

#[test]
fn test_order_for_another_party() {
    let (env, swap, token) = setup();
    common::refuses_an_order_for_another_party(&env, swap, token);
}

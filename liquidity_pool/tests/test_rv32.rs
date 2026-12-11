mod common;

use std::path::PathBuf;
use thruput_sdk::*;

fn thruput_artifact(file_name: &str) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target"))
        .join("thruput")
        .join(file_name)
}

/// The token is a separate project, which `make build` builds into its own
/// `target` folder.
fn token_artifact() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../token/target/thruput/token.rv32a")
}

fn setup() -> (TestEnvironmentHandle, SHA256Hash, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let pool = env.setup_create_contract(&load_rv32_contract(thruput_artifact(
        "liquidity_pool.rv32a",
    )));
    let token = env.setup_create_contract(&load_rv32_contract(token_artifact()));
    (env, pool, token)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_rv32() {
    let (env, pool, token) = setup();
    common::deposits_swaps_and_withdraws(&env, pool, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn deposit_amount_zero_should_panic_rv32() {
    let (env, pool, token) = setup();
    common::refuses_zero_deposit(&env, pool, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn swap_reserve_one_nonzero_other_zero_rv32() {
    let (env, pool, token) = setup();
    common::refuses_swap_from_empty_pool(&env, pool, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_withdraw_needs_shares_rv32() {
    let (env, pool, token) = setup();
    common::refuses_withdrawal_without_shares(&env, pool, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_one_pool_change_per_block_rv32() {
    let (env, pool, token) = setup();
    common::one_pool_change_per_block(&env, pool, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_large_amounts_rv32() {
    let (env, pool, token) = setup();
    common::handles_large_amounts(&env, pool, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_invariant_overflow_rv32() {
    let (env, pool, token) = setup();
    common::invariant_overflow(&env, pool, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_deposit_for_no_shares_rv32() {
    let (env, pool, token) = setup();
    common::refuses_a_deposit_for_no_shares(&env, pool, token);
}

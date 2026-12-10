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
    let offer =
        env.setup_create_contract(&load_rv32_contract(thruput_artifact("single_offer.rv32a")));
    let token = env.setup_create_contract(&load_rv32_contract(token_artifact()));
    (env, offer, token)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_rv32() {
    let (env, offer, token) = setup();
    common::trades(&env, offer, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_seller_and_prices_rv32() {
    let (env, offer, token) = setup();
    common::enforces_seller_and_prices(&env, offer, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_same_block_trades_rv32() {
    let (env, offer, token) = setup();
    common::same_block_trades_merge(&env, offer, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_price_update_applies_next_block_rv32() {
    let (env, offer, token) = setup();
    common::price_update_applies_from_the_next_block(&env, offer, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_trade_overflow_rv32() {
    let (env, offer, token) = setup();
    common::refuses_trade_that_overflows(&env, offer, token);
}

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
    let swap =
        env.setup_create_contract(&load_rv32_contract(thruput_artifact("atomic_swap.rv32a")));
    let token = env.setup_create_contract(&load_rv32_contract(token_artifact()));
    (env, swap, token)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_atomic_swap_rv32() {
    let (env, swap, token) = setup();
    common::swaps(&env, swap, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_another_key_rv32() {
    let (env, swap, token) = setup();
    common::refuses_another_key(&env, swap, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_unregistered_party_rv32() {
    let (env, swap, token) = setup();
    common::refuses_unregistered_party(&env, swap, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_unmatched_orders_rv32() {
    let (env, swap, token) = setup();
    common::refuses_unmatched_orders(&env, swap, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_order_fills_once_rv32() {
    let (env, swap, token) = setup();
    common::fills_an_order_once(&env, swap, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_same_block_swaps_rv32() {
    let (env, swap, token) = setup();
    common::same_block_swaps(&env, swap, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_prune_rv32() {
    let (env, swap, token) = setup();
    common::prunes_expired_orders(&env, swap, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_nonces_are_per_party_rv32() {
    let (env, swap, token) = setup();
    common::nonces_are_per_party(&env, swap, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_order_for_another_party_rv32() {
    let (env, swap, token) = setup();
    common::refuses_an_order_for_another_party(&env, swap, token);
}

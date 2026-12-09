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

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let contract = load_rv32_contract(thruput_artifact("token.rv32a"));
    let env = TestEnvironment::no_cost();
    let hash = env.setup_create_contract(&contract);
    (env, hash)
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_rv32() {
    let (env, hash) = setup();
    common::token_flow(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_admin_and_minter_rv32() {
    let (env, hash) = setup();
    common::admin_and_minter_roles(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_burn_rv32() {
    let (env, hash) = setup();
    common::burns(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn transfer_insufficient_balance_rv32() {
    let (env, hash) = setup();
    common::refuses_insufficient_balance(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn transfer_from_insufficient_allowance_rv32() {
    let (env, hash) = setup();
    common::refuses_insufficient_allowance(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn decimal_is_over_eighteen_rv32() {
    let (env, hash) = setup();
    common::refuses_more_than_eighteen_decimals(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_zero_allowance_rv32() {
    let (env, hash) = setup();
    common::zero_transfer_from_needs_no_allowance(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_allowance_expires_rv32() {
    let (env, hash) = setup();
    common::allowance_expires(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_erc20_conformance_rv32() {
    let (env, hash) = setup();
    common::passes_erc20_conformance(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_open_policy_only_rv32() {
    let (env, hash) = setup();
    common::refuses_issuer_policy(&env, &hash);
}

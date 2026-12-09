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
    let mint_lock = load_rv32_contract(thruput_artifact("mint_lock.rv32a"));
    let token = load_rv32_contract(token_artifact());
    let mint_lock = env.setup_create_contract(&mint_lock);
    let token = env.setup_create_contract(&token);
    (env, mint_lock, token)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_rv32() {
    let (env, mint_lock, token) = setup();
    common::mints_within_limit(&env, mint_lock, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_disallow_negative_rv32() {
    let (env, mint_lock, token) = setup();
    common::refuses_negative_amounts(&env, mint_lock, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_roles_and_limits_rv32() {
    let (env, mint_lock, token) = setup();
    common::enforces_roles_and_limits(&env, mint_lock, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_same_block_mints_rv32() {
    let (env, mint_lock, token) = setup();
    common::same_block_mints_merge_within_the_limit(&env, mint_lock, token);
}

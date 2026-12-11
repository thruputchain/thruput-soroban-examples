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
    let account = env.setup_create_contract(&load_rv32_contract(thruput_artifact(
        "modular_account.rv32a",
    )));
    let token = env.setup_create_contract(&load_rv32_contract(token_artifact()));
    (env, account, token)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_rv32() {
    let (env, account, token) = setup();
    common::signer_acts_for_account(&env, account, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_unknown_delegate_is_rejected_rv32() {
    let (env, account, token) = setup();
    common::refuses_unknown_delegate(&env, account, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_empty_delegates_is_rejected_rv32() {
    let (env, account, token) = setup();
    common::refuses_empty_delegates(&env, account, token);
}

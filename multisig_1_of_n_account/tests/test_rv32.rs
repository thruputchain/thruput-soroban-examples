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
        "multisig_1_of_n_account.rv32a",
    )));
    let token = env.setup_create_contract(&load_rv32_contract(token_artifact()));
    (env, account, token)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_registers_signers_rv32() {
    let (env, account, token) = setup();
    common::registers_signers(&env, account, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_1of2_success_rv32() {
    let (env, account, token) = setup();
    common::one_of_two_keys_signs(&env, account, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_1of2_unknown_signer_rv32() {
    let (env, account, token) = setup();
    common::refuses_unknown_signer(&env, account, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_1of2_failed_verification_rv32() {
    let (env, account, token) = setup();
    common::refuses_bad_signature(&env, account, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_initializes_once_rv32() {
    let (env, account, token) = setup();
    common::initializes_once(&env, account, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_call_from_another_address_rv32() {
    let (env, account, token) = setup();
    common::refuses_call_from_another_address(&env, account, token);
}

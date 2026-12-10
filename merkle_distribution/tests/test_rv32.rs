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
    let distribution = env.setup_create_contract(&load_rv32_contract(thruput_artifact(
        "merkle_distribution.rv32a",
    )));
    let token = env.setup_create_contract(&load_rv32_contract(token_artifact()));
    (env, distribution, token)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_valid_claim_rv32() {
    let (env, distribution, token) = setup();
    common::valid_claim(&env, distribution, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_double_claim_rv32() {
    let (env, distribution, token) = setup();
    common::double_claim(&env, distribution, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_bad_claim_rv32() {
    let (env, distribution, token) = setup();
    common::bad_claim(&env, distribution, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_funding_needs_allowance_rv32() {
    let (env, distribution, token) = setup();
    common::funding_needs_an_allowance(&env, distribution, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_same_block_claims_rv32() {
    let (env, distribution, token) = setup();
    common::same_block_claims(&env, distribution, token);
}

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
    let timelock =
        env.setup_create_contract(&load_rv32_contract(thruput_artifact("timelock.rv32a")));
    let token = env.setup_create_contract(&load_rv32_contract(token_artifact()));
    (env, timelock, token)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_deposit_and_claim_rv32() {
    let (env, timelock, token) = setup();
    common::deposit_and_claim(&env, timelock, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_double_deposit_not_possible_rv32() {
    let (env, timelock, token) = setup();
    common::refuses_second_deposit(&env, timelock, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_unauthorized_claim_not_possible_rv32() {
    let (env, timelock, token) = setup();
    common::refuses_claim_by_another_caller(&env, timelock, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_out_of_time_bound_claim_not_possible_rv32() {
    let (env, timelock, token) = setup();
    common::refuses_claim_outside_time_bound(&env, timelock, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_double_claim_not_possible_rv32() {
    let (env, timelock, token) = setup();
    common::refuses_second_claim(&env, timelock, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_deposit_after_claim_not_possible_rv32() {
    let (env, timelock, token) = setup();
    common::refuses_deposit_after_claim(&env, timelock, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_deposit_needs_the_callers_allowance_rv32() {
    let (env, timelock, token) = setup();
    common::deposit_spends_only_the_callers_tokens(&env, timelock, token);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_one_claim_per_block_rv32() {
    let (env, timelock, token) = setup();
    common::one_claim_per_block(&env, timelock, token);
}

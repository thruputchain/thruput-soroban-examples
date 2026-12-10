mod common;

use std::path::PathBuf;
use thruput_sdk::*;

/// Every member of the workspace builds into the same `target`.
fn thruput_artifact(file_name: &str) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("../target"))
        .join("thruput")
        .join(file_name)
}

fn setup() -> (
    TestEnvironmentHandle,
    ContractHash<contract_c::ContractCClient>,
) {
    let env = TestEnvironment::no_cost();
    let c = load_rv32_contract(thruput_artifact("contract_c.rv32a"));
    let c_hash = ContractHash::new(env.setup_create_contract(&c));
    (env, c_hash)
}

#[test]
#[ignore = "requires RV32 build — run via `make test` at the example root"]
fn test_authorizers_token_rv32() {
    let (env, c_hash) = setup();
    common::accepts_the_authorizers_token(&env, c_hash);
}

#[test]
#[ignore = "requires RV32 build — run via `make test` at the example root"]
fn test_another_minters_token_rv32() {
    let (env, c_hash) = setup();
    common::refuses_another_minters_token(&env, c_hash);
}

#[test]
#[ignore = "requires RV32 build — run via `make test` at the example root"]
fn test_token_for_another_contract_rv32() {
    let (env, c_hash) = setup();
    common::refuses_a_token_for_another_contract(&env, c_hash);
}

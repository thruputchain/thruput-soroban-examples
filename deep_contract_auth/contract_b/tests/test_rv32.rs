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

type Hashes = (
    TestEnvironmentHandle,
    ContractHash<contract_b::ContractBClient>,
    ContractHash<contract_c::ContractCClient>,
);

fn setup() -> Hashes {
    let env = TestEnvironment::no_cost();
    let b = load_rv32_contract(thruput_artifact("contract_b.rv32a"));
    let c = load_rv32_contract(thruput_artifact("contract_c.rv32a"));
    let b_hash = ContractHash::new(env.setup_create_contract(&b));
    let c_hash = ContractHash::new(env.setup_create_contract(&c));
    (env, b_hash, c_hash)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test` at the example root"]
fn test_passes_token_rv32() {
    let (env, b_hash, c_hash) = setup();
    common::passes_the_token_to_c(&env, b_hash, c_hash);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test` at the example root"]
fn test_another_caller_rv32() {
    let (env, b_hash, c_hash) = setup();
    common::refuses_another_caller(&env, b_hash, c_hash);
}

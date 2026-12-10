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

/// Contract C is a separate project, which `make build` builds into its own
/// `target` folder.
fn contract_c_artifact() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../contract_c/target/thruput/contract_c.rv32a")
}

type Hashes = (
    TestEnvironmentHandle,
    ContractHash<contract_b::ContractBClient>,
    ContractHash<contract_c::ContractCClient>,
);

fn setup() -> Hashes {
    let env = TestEnvironment::no_cost();
    let b = load_rv32_contract(thruput_artifact("contract_b.rv32a"));
    let c = load_rv32_contract(contract_c_artifact());
    let b_hash = ContractHash::new(env.setup_create_contract(&b));
    let c_hash = ContractHash::new(env.setup_create_contract(&c));
    (env, b_hash, c_hash)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_passes_token_rv32() {
    let (env, b_hash, c_hash) = setup();
    common::passes_the_token_to_c(&env, b_hash, c_hash);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_another_caller_rv32() {
    let (env, b_hash, c_hash) = setup();
    common::refuses_another_caller(&env, b_hash, c_hash);
}

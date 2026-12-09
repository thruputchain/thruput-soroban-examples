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

/// Contract A is a separate project, which `make build` builds into its own
/// `target` folder.
fn contract_a_artifact() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../contract_a/target/thruput/contract_a.rv32a")
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_rv32() {
    let env = TestEnvironment::no_cost();
    let a = load_rv32_contract(contract_a_artifact());
    let b = load_rv32_contract(thruput_artifact("contract_b.rv32a"));
    let a_hash = ContractHash::new(env.setup_create_contract(&a));
    let b_hash = ContractHash::new(env.setup_create_contract(&b));
    common::adds_through_contract_a(&env, a_hash, b_hash);
}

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

#[test]
#[ignore = "requires RV32 build — run via `make test` at the example root"]
fn test_rv32() {
    let contract = load_rv32_contract(thruput_artifact("deployer_test_contract.rv32a"));
    let env = TestEnvironment::no_cost();
    let hash = ContractHash::new(env.setup_create_contract(&contract));
    common::initializes_once(&env, hash);
}

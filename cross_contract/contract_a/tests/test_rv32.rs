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

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let contract = load_rv32_contract(thruput_artifact("contract_a.rv32a"));
    let env = TestEnvironment::no_cost();
    let hash = env.setup_create_contract(&contract);
    (env, hash)
}

#[test]
#[ignore = "requires RV32 build — run via `make test` at the example root"]
fn test_add_rv32() {
    let (env, hash) = setup();
    common::adds(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `make test` at the example root"]
fn test_overflow_rv32() {
    let (env, hash) = setup();
    common::panics_on_overflow(&env, &hash);
}

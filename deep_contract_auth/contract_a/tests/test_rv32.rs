mod common;

use common::Hashes;
use std::path::PathBuf;
use thruput_sdk::*;

fn thruput_artifact(file_name: &str) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target"))
        .join("thruput")
        .join(file_name)
}

/// Contracts B and C are separate projects, which `make build` builds into
/// their own `target` folders.
fn other_artifact(project: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(project)
        .join("target/thruput")
        .join(format!("{project}.rv32a"))
}

#[test]
#[ignore = "requires RV32 builds of all three contracts — run via `make test`"]
fn test_rv32() {
    let env = TestEnvironment::no_cost();
    let a = load_rv32_contract(thruput_artifact("contract_a.rv32a"));
    let b = load_rv32_contract(other_artifact("contract_b"));
    let c = load_rv32_contract(other_artifact("contract_c"));
    let hashes = Hashes {
        a: ContractHash::new(env.setup_create_contract(&a)),
        b: ContractHash::new(env.setup_create_contract(&b)),
        c: ContractHash::new(env.setup_create_contract(&c)),
    };
    common::authorizes_the_deep_call(&env, hashes);
}

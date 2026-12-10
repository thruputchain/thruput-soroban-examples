mod common;

use common::Hashes;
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
#[ignore = "requires RV32 builds of all three contracts — run via `make test` at the example root"]
fn test_rv32() {
    let env = TestEnvironment::no_cost();
    let a = load_rv32_contract(thruput_artifact("contract_a.rv32a"));
    let b = load_rv32_contract(thruput_artifact("contract_b.rv32a"));
    let c = load_rv32_contract(thruput_artifact("contract_c.rv32a"));
    let hashes = Hashes {
        a: ContractHash::new(env.setup_create_contract(&a)),
        b: ContractHash::new(env.setup_create_contract(&b)),
        c: ContractHash::new(env.setup_create_contract(&c)),
    };
    common::authorizes_the_deep_call(&env, hashes);
}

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
    ContractHash<deployer::DeployerClient>,
    ContractHash<deployer_test_contract::ContractClient>,
) {
    let env = TestEnvironment::no_cost();
    let deployer = load_rv32_contract(thruput_artifact("deployer.rv32a"));
    let deployer = ContractHash::new(env.setup_create_contract(&deployer));
    let contract = load_rv32_contract(thruput_artifact("deployer_test_contract.rv32a"));
    let contract = ContractHash::new(env.setup_create_contract(&contract));
    (env, deployer, contract)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test` at the example root"]
fn test_rv32() {
    let (env, deployer, contract) = setup();
    common::admin_deploys_and_initializes(&env, deployer, contract);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test` at the example root"]
fn test_not_admin_rv32() {
    let (env, deployer, contract) = setup();
    common::refuses_another_caller(&env, deployer, contract);
}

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

/// The deployed contract is a separate project, which `make build` builds
/// into its own `target` folder.
fn contract_artifact() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../contract/target/thruput/deployer_test_contract.rv32a")
}

fn setup() -> (
    TestEnvironmentHandle,
    ContractHash<deployer::DeployerClient>,
    ContractHash<deployer_test_contract::ContractClient>,
) {
    let env = TestEnvironment::no_cost();
    let deployer = load_rv32_contract(thruput_artifact("deployer.rv32a"));
    let deployer = ContractHash::new(env.setup_create_contract(&deployer));
    let contract = load_rv32_contract(contract_artifact());
    let contract = ContractHash::new(env.setup_create_contract(&contract));
    (env, deployer, contract)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_rv32() {
    let (env, deployer, contract) = setup();
    common::admin_deploys_and_initializes(&env, deployer, contract);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_not_admin_rv32() {
    let (env, deployer, contract) = setup();
    common::refuses_another_caller(&env, deployer, contract);
}

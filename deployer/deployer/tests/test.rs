mod common;

use thruput_sdk::*;

fn setup() -> (
    TestEnvironmentHandle,
    ContractHash<deployer::DeployerClient>,
    ContractHash<deployer_test_contract::ContractClient>,
) {
    let env = TestEnvironment::no_cost();
    let deployer = ContractHash::of_mock(&deployer::register_mock_contract(&env));
    let contract = ContractHash::of_mock(&deployer_test_contract::register_mock_contract(&env));
    (env, deployer, contract)
}

#[test]
fn test() {
    let (env, deployer, contract) = setup();
    common::admin_deploys_and_initializes(&env, deployer, contract);
}

#[test]
fn test_not_admin() {
    let (env, deployer, contract) = setup();
    common::refuses_another_caller(&env, deployer, contract);
}

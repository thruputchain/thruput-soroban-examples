mod common;

use thruput_sdk::*;

fn setup() -> (
    TestEnvironmentHandle,
    ContractHash<contract_c::ContractCClient>,
) {
    let env = TestEnvironment::no_cost();
    let c_hash = ContractHash::of_mock(&contract_c::register_mock_contract(&env));
    (env, c_hash)
}

#[test]
fn test_authorizers_token() {
    let (env, c_hash) = setup();
    common::accepts_the_authorizers_token(&env, c_hash);
}

#[test]
fn test_another_minters_token() {
    let (env, c_hash) = setup();
    common::refuses_another_minters_token(&env, c_hash);
}

#[test]
fn test_token_for_another_contract() {
    let (env, c_hash) = setup();
    common::refuses_a_token_for_another_contract(&env, c_hash);
}

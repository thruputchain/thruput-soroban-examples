mod common;

use thruput_sdk::*;

type Hashes = (
    TestEnvironmentHandle,
    ContractHash<contract_b::ContractBClient>,
    ContractHash<contract_c::ContractCClient>,
);

fn setup() -> Hashes {
    let env = TestEnvironment::no_cost();
    let b_hash = ContractHash::of_mock(&contract_b::register_mock_contract(&env));
    let c_hash = ContractHash::of_mock(&contract_c::register_mock_contract(&env));
    (env, b_hash, c_hash)
}

#[test]
fn test_passes_token() {
    let (env, b_hash, c_hash) = setup();
    common::passes_the_token_to_c(&env, b_hash, c_hash);
}

#[test]
fn test_another_caller() {
    let (env, b_hash, c_hash) = setup();
    common::refuses_another_caller(&env, b_hash, c_hash);
}

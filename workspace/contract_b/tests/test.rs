mod common;

use thruput_sdk::*;

#[test]
fn test() {
    let env = TestEnvironment::no_cost();
    let a_hash = ContractHash::of_mock(&contract_a::register_mock_contract(&env));
    let b_hash = ContractHash::of_mock(&contract_b::register_mock_contract(&env));
    common::adds_through_contract_a(&env, a_hash, b_hash);
}

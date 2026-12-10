mod common;

use common::Hashes;
use thruput_sdk::*;

#[test]
fn test() {
    let env = TestEnvironment::no_cost();
    let hashes = Hashes {
        a: ContractHash::of_mock(&contract_a::register_mock_contract(&env)),
        b: ContractHash::of_mock(&contract_b::register_mock_contract(&env)),
        c: ContractHash::of_mock(&contract_c::register_mock_contract(&env)),
    };
    common::authorizes_the_deep_call(&env, hashes);
}

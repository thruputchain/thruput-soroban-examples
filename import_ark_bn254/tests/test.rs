mod common;

use import_ark_bn254::register_mock_contract;
use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let hash = *register_mock_contract(&env).as_hash();
    (env, hash)
}

#[test]
fn test_random_points() {
    let (env, hash) = setup();
    common::random_points(&env, &hash);
}

#[test]
fn test_identity_pairs_to_one() {
    let (env, hash) = setup();
    common::identity_pairs_to_one(&env, &hash);
}

#[test]
fn test_invalid_point() {
    let (env, hash) = setup();
    common::invalid_point(&env, &hash);
}

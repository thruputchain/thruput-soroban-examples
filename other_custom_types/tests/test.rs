mod common;

use other_custom_types::register_mock_contract;
use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let hash = *register_mock_contract(&env).as_hash();
    (env, hash)
}

#[test]
fn test() {
    let (env, hash) = setup();
    common::returns_odd_number(&env, &hash);
}

#[test]
fn test_even() {
    let (env, hash) = setup();
    common::rejects_even_number(&env, &hash);
}

#[test]
fn test_round_trip() {
    let (env, hash) = setup();
    common::round_trips_every_type(&env, &hash);
}

#[test]
fn test_auth() {
    let (env, hash) = setup();
    common::authorizes_only_the_address(&env, &hash);
}

#[test]
fn test_count() {
    let (env, hash) = setup();
    common::counts(&env, &hash);
}

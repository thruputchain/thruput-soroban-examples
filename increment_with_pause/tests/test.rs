mod common;

use thruput_sdk::*;

/// The increment contract, the mock pause contract, and the real pause
/// contract, all as native Rust code.
fn setup() -> (
    TestEnvironmentHandle,
    ContractHash<increment_with_pause::IncrementContractClient>,
    ContractHash<increment_with_pause::PauseClient>,
    ContractHash<increment_with_pause::PauseClient>,
) {
    let env = TestEnvironment::no_cost();
    // Registered by type, not with `register_mock_contract`: the mock pause
    // contract in the tests belongs to this package too.
    let increment =
        ContractHash::of_mock(&env.register_mock(increment_with_pause::IncrementContract::__mock));
    let mock = common::register_mock_pause(&env);
    let pause = ContractHash::of_mock(&pause::register_mock_contract(&env));
    (env, increment, mock, pause)
}

#[test]
fn test_notpaused() {
    let (env, increment, mock, _) = setup();
    common::increments_when_not_paused(&env, increment, mock);
}

#[test]
fn test_paused() {
    let (env, increment, mock, _) = setup();
    common::throws_when_paused(&env, increment, mock);
}

#[test]
fn test_real() {
    let (env, increment, _, pause) = setup();
    common::follows_the_pause_contract(&env, increment, pause);
}

#[test]
fn test_same_block() {
    let (env, increment, _, pause) = setup();
    common::pause_takes_effect_next_block(&env, increment, pause);
}

#[test]
fn test_initialize_once() {
    let (env, increment, _, pause) = setup();
    common::initializes_once(&env, increment, pause);
}

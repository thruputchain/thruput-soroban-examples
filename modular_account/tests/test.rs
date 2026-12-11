mod common;

use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let account = *modular_account::register_mock_contract(&env).as_hash();
    let token = *token::register_mock_contract(&env).as_hash();
    (env, account, token)
}

#[test]
fn test() {
    let (env, account, token) = setup();
    common::signer_acts_for_account(&env, account, token);
}

#[test]
fn test_unknown_delegate_is_rejected() {
    let (env, account, token) = setup();
    common::refuses_unknown_delegate(&env, account, token);
}

#[test]
fn test_empty_delegates_is_rejected() {
    let (env, account, token) = setup();
    common::refuses_empty_delegates(&env, account, token);
}

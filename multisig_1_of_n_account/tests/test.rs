mod common;

use multisig_1_of_n_account::Account;
use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let account = *multisig_1_of_n_account::register_mock_contract(&env).as_hash();
    let token = *token::register_mock_contract(&env).as_hash();
    (env, account, token)
}

#[test]
fn test_registers_signers() {
    let (env, account, token) = setup();
    common::registers_signers(&env, account, token);
}

#[test]
fn test_1of2_success() {
    let (env, account, token) = setup();
    common::one_of_two_keys_signs(&env, account, token);
}

#[test]
fn test_1of2_unknown_signer() {
    let (env, account, token) = setup();
    common::refuses_unknown_signer(&env, account, token);
}

#[test]
fn test_1of2_failed_verification() {
    let (env, account, token) = setup();
    common::refuses_bad_signature(&env, account, token);
}

#[test]
fn test_initializes_once() {
    let (env, account, token) = setup();
    common::initializes_once(&env, account, token);
}

#[test]
fn test_call_from_another_address() {
    let (env, account, token) = setup();
    common::refuses_call_from_another_address(&env, account, token);
}

/// A transaction from the account itself moves the account's tokens. The
/// test environment runs a closure as a transaction's root frame, not the
/// deployed code, so the closure calls `invoke` on the account's state. This
/// test is native only. It does not check signatures: the tests above do.
#[test]
fn test_root_invocation_moves_tokens() {
    let (env, account, token) = setup();
    let contracts = common::setup(&env, account, token);

    let (entrypoint, calldata) = common::transfer_call(common::user("receiver"), 100);
    let result = env.transact(|tx| {
        tx.call(&contracts.account).run(move || {
            let account = storage::contract_state_root::<Account>();
            account.invoke(&contracts.token, entrypoint, u64::MAX, &calldata)
        })
    });
    result.assert_success();
    env.advance_block();

    assert_eq!(
        common::balance(&env, contracts, common::user("receiver")),
        100
    );
    assert_eq!(common::balance(&env, contracts, contracts.account), 900);
}

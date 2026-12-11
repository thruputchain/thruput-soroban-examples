mod common;

use account::{AccountContract, Error};
use common::{Contracts, claim, user};
use std::panic::AssertUnwindSafe;
use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let account = *account::register_mock_contract(&env).as_hash();
    let token = *token::register_mock_contract(&env).as_hash();
    (env, account, token)
}

#[test]
fn test_admission() {
    let (env, account, token) = setup();
    common::admits_by_signed_weight(&env, account, token);
}

#[test]
fn test_invalid_signers() {
    let (env, account, _) = setup();
    common::refuses_invalid_signers(&env, account);
}

#[test]
fn test_calls_from_another_address() {
    let (env, account, token) = setup();
    common::refuses_calls_from_another_address(&env, account, token);
}

/// Runs `op` as a transaction from the account that `signers` of its signers
/// signed. The test environment runs a closure as a transaction's root frame,
/// not the deployed code, so the closure calls the method on the account's
/// state. It does not check signatures: `test_admission` does.
fn as_account<T: WriteXDR>(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    signers: u32,
    op: impl FnOnce(&mut AccountContract) -> T,
) -> TransactResult {
    let result = env
        .transaction()
        .with_auth_claim(claim(signers))
        .transact(|tx| {
            tx.call(&contracts.account).run(AssertUnwindSafe(move || {
                let mut account = storage::contract_state_root::<AccountContract>();
                op(&mut account)
            }))
        });
    env.advance_block();
    result
}

fn assert_not_enough_signers(result: TransactResult) {
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotEnoughSigners);
}

/// The Soroban `test_token_auth`, with real token calls. One signer spends
/// freely until the token has a limit. Adding a limit needs every signer.
/// Then one signer can spend up to the limit, and every signer can spend
/// more. Native only.
#[test]
fn test_token_auth() {
    let (env, account, token) = setup();
    let contracts = common::setup(&env, account, token);
    let token = contracts.token;
    let (receiver, spender) = (user("receiver"), user("spender"));

    // No limit yet: one signer transfers 1000.
    as_account(&env, contracts, 1, |a| a.transfer(&token, &receiver, 1000)).assert_success();

    // One signer cannot add a limit. Both can.
    assert_not_enough_signers(as_account(&env, contracts, 1, |a| {
        a.add_limit(token.address(), 1000)
    }));
    as_account(&env, contracts, 2, |a| a.add_limit(token.address(), 1000)).assert_success();

    // One signer cannot spend more than the limit.
    assert_not_enough_signers(as_account(&env, contracts, 1, |a| {
        a.transfer(&token, &receiver, 1001)
    }));
    assert_not_enough_signers(as_account(&env, contracts, 1, |a| {
        a.adjust_allowance(&token, &spender, 1001)
    }));
    assert_not_enough_signers(as_account(&env, contracts, 1, |a| {
        a.burn(&Address::new(*token.address()), 1001)
    }));

    // One signer can spend up to the limit.
    as_account(&env, contracts, 1, |a| {
        a.adjust_allowance(&token, &spender, 1000)
    })
    .assert_success();
    as_account(&env, contracts, 1, |a| a.transfer(&token, &receiver, 1000)).assert_success();
    as_account(&env, contracts, 1, |a| {
        a.burn(&Address::new(*token.address()), 1000)
    })
    .assert_success();

    // Both signers can spend any amount.
    as_account(&env, contracts, 2, |a| {
        a.transfer(&token, &receiver, 10_000)
    })
    .assert_success();

    let balances = common::act(&env, "reader", move || {
        let token = token.client();
        (
            token.get_balance_of(&receiver),
            token.get_balance_of(&contracts.account),
            token.allowance(&contracts.account, &spender),
        )
    })
    .assert_return_as::<(i128, i128, i128)>();
    assert_eq!(balances, (12_000, 7000, 1000));
}

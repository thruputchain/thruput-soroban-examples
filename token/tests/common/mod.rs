use std::panic::UnwindSafe;
use thruput_erc20_controls_if::ERC20BurnClient;
use thruput_erc20_if::{ERC20AllowanceExpiryClient, ERC20Client, ERC20Error};
use thruput_erc20_metadata_if::{ERC20MetadataClient, Name, Symbol};
use thruput_sdk::*;
use token::{TokenClient, TokenError};

static NONCE: SHA256Hash = sha256_static!("TOKEN_NONCE");

/// The block through which test approvals stay spendable, like the Soroban
/// test's `expiration_ledger` of 200.
const EXPIRY: i64 = 200;

fn user(name: &str) -> ContractAddress {
    ContractAddress::named(name)
}

/// `caller` runs `f` in one transaction. The block is then committed, so the
/// next transaction sees the result.
fn act<T: WriteXDR>(
    env: &TestEnvironmentHandle,
    caller: &str,
    f: impl FnOnce() -> T + UnwindSafe,
) -> TransactResult {
    let caller = user(caller);
    let result = env.transact(|tx| tx.call(&caller).run(f));
    env.advance_block();
    result
}

/// Deploys the token and initializes it with metadata, in one transaction.
fn deploy_token(
    env: &TestEnvironmentHandle,
    contract_hash: &SHA256Hash,
    admin: &str,
    decimals: u32,
) -> TransactResult {
    let hash = *contract_hash;
    let admin = user(admin);
    act(env, "deployer", move || {
        let token = deploy_contract(&NONCE, &hash);
        ERC20MetadataClient::new(&token).initialize(
            &admin,
            Some(Name::try_from("name").unwrap()),
            Some(Symbol::try_from("symbol").unwrap()),
            Some(decimals),
        );
        token
    })
}

/// Like the Soroban test's `create_token`: 7 decimals, "name", "symbol".
fn create_token(
    env: &TestEnvironmentHandle,
    contract_hash: &SHA256Hash,
    admin: &str,
) -> ContractAddress {
    deploy_token(env, contract_hash, admin, 7).assert_return_as()
}

fn balance(env: &TestEnvironmentHandle, token: ContractAddress, owner: &str) -> i128 {
    let owner = user(owner);
    act(env, "reader", move || {
        ERC20Client::new(&token).get_balance_of(&owner)
    })
    .assert_return_as()
}

fn allowance(
    env: &TestEnvironmentHandle,
    token: ContractAddress,
    owner: &str,
    spender: &str,
) -> i128 {
    let (owner, spender) = (user(owner), user(spender));
    act(env, "reader", move || {
        ERC20Client::new(&token).allowance(&owner, &spender)
    })
    .assert_return_as()
}

fn mint(
    env: &TestEnvironmentHandle,
    token: ContractAddress,
    admin: &str,
    to: &str,
    amount: i128,
) -> TransactResult {
    let to = user(to);
    act(env, admin, move || {
        ERC20Client::new(&token).mint(&to, amount)
    })
}

/// Soroban's `approve(from, spender, amount, expiration_ledger)`: an absolute,
/// expiring allowance. On Thruput, `reset_allowance` sets it to zero with an
/// expiry, then `adjust_allowance` adds the amount, in one transaction.
fn approve(
    env: &TestEnvironmentHandle,
    token: ContractAddress,
    from: &str,
    spender: &str,
    amount: i128,
) {
    let spender = user(spender);
    act(env, from, move || {
        ERC20AllowanceExpiryClient::new(&token).reset_allowance(&spender, BlockHeight::new(EXPIRY));
        ERC20Client::new(&token).adjust_allowance(&spender, amount);
    })
    .assert_success();
}

fn transfer(
    env: &TestEnvironmentHandle,
    token: ContractAddress,
    from: &str,
    to: &str,
    amount: i128,
) -> TransactResult {
    let to = user(to);
    act(env, from, move || {
        ERC20Client::new(&token).transfer(&to, amount)
    })
}

fn transfer_from(
    env: &TestEnvironmentHandle,
    token: ContractAddress,
    spender: &str,
    from: &str,
    to: &str,
    amount: i128,
) -> TransactResult {
    let (from, to) = (user(from), user(to));
    act(env, spender, move || {
        ERC20Client::new(&token).transfer_from(&from, &to, amount)
    })
}

// Both test entry points call these functions with their registered contract.

/// The Soroban `test`: mint, approve, transfer, transfer from, change the
/// admin, and approve again. Each call is made by the address that Soroban's
/// test checks with `env.auths()`.
pub fn token_flow(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let token = create_token(env, contract_hash, "admin1");

    mint(env, token, "admin1", "user1", 1000).assert_success();
    assert_eq!(balance(env, token, "user1"), 1000);

    approve(env, token, "user2", "user3", 500);
    assert_eq!(allowance(env, token, "user2", "user3"), 500);

    transfer(env, token, "user1", "user2", 600).assert_success();
    assert_eq!(balance(env, token, "user1"), 400);
    assert_eq!(balance(env, token, "user2"), 600);

    transfer_from(env, token, "user3", "user2", "user1", 400).assert_success();
    assert_eq!(balance(env, token, "user1"), 800);
    assert_eq!(balance(env, token, "user2"), 200);

    transfer(env, token, "user1", "user3", 300).assert_success();
    assert_eq!(balance(env, token, "user1"), 500);
    assert_eq!(balance(env, token, "user3"), 300);

    let admin2 = user("admin2");
    act(env, "admin1", move || {
        TokenClient::new(&token).set_admin(&admin2)
    })
    .assert_success();

    // Increase to 500, then set to 0.
    approve(env, token, "user2", "user3", 500);
    assert_eq!(allowance(env, token, "user2", "user3"), 500);
    approve(env, token, "user2", "user3", 0);
    assert_eq!(allowance(env, token, "user2", "user3"), 0);
}

/// Only the admin can mint and change the admin. After `set_admin`, the old
/// admin can do neither, and the new admin can mint.
pub fn only_admin_mints(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let token = create_token(env, contract_hash, "admin1");

    let result = mint(env, token, "user1", "user1", 1000);
    assert_eq!(
        result.assert_abort_as::<ERC20Error>(),
        ERC20Error::MustBeContractOwner
    );

    let admin2 = user("admin2");
    let result = act(env, "user1", move || {
        TokenClient::new(&token).set_admin(&admin2)
    });
    assert_eq!(
        result.assert_abort_as::<ERC20Error>(),
        ERC20Error::MustBeContractOwner
    );

    act(env, "admin1", move || {
        TokenClient::new(&token).set_admin(&admin2)
    })
    .assert_success();
    let result = mint(env, token, "admin1", "user1", 1000);
    assert_eq!(
        result.assert_abort_as::<ERC20Error>(),
        ERC20Error::MustBeContractOwner
    );
    mint(env, token, "admin2", "user1", 1000).assert_success();
    assert_eq!(balance(env, token, "user1"), 1000);
}

/// The Soroban `test_burn`: burn from an allowance, then burn directly.
pub fn burns(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let token = create_token(env, contract_hash, "admin");

    mint(env, token, "admin", "user1", 1000).assert_success();
    assert_eq!(balance(env, token, "user1"), 1000);

    approve(env, token, "user1", "user2", 500);
    assert_eq!(allowance(env, token, "user1", "user2"), 500);

    let user1 = user("user1");
    act(env, "user2", move || {
        ERC20BurnClient::new(&token).burn_from(&user1, 500)
    })
    .assert_success();
    assert_eq!(allowance(env, token, "user1", "user2"), 0);
    assert_eq!(balance(env, token, "user1"), 500);
    assert_eq!(balance(env, token, "user2"), 0);

    act(env, "user1", move || ERC20BurnClient::new(&token).burn(500)).assert_success();
    assert_eq!(balance(env, token, "user1"), 0);
    assert_eq!(balance(env, token, "user2"), 0);
}

/// The Soroban `transfer_insufficient_balance`: the transfer throws
/// `ERC20Error::TooLarge`.
pub fn refuses_insufficient_balance(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let token = create_token(env, contract_hash, "admin");
    mint(env, token, "admin", "user1", 1000).assert_success();

    let result = transfer(env, token, "user1", "user2", 1001);
    assert_eq!(result.assert_abort_as::<ERC20Error>(), ERC20Error::TooLarge);
    assert_eq!(balance(env, token, "user1"), 1000);
}

/// The Soroban `transfer_from_insufficient_allowance`: the transfer throws
/// `ERC20Error::TooLarge`.
pub fn refuses_insufficient_allowance(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let token = create_token(env, contract_hash, "admin");
    mint(env, token, "admin", "user1", 1000).assert_success();
    approve(env, token, "user1", "user3", 100);
    assert_eq!(allowance(env, token, "user1", "user3"), 100);

    let result = transfer_from(env, token, "user3", "user1", "user2", 101);
    assert_eq!(result.assert_abort_as::<ERC20Error>(), ERC20Error::TooLarge);
    assert_eq!(allowance(env, token, "user1", "user3"), 100);
}

/// The Soroban `decimal_is_over_eighteen`: initializing with 19 decimals
/// throws `TokenError::DecimalsTooLarge`.
pub fn refuses_more_than_eighteen_decimals(
    env: &TestEnvironmentHandle,
    contract_hash: &SHA256Hash,
) {
    let result = deploy_token(env, contract_hash, "admin", 19);
    assert_eq!(
        result.assert_abort_as::<TokenError>(),
        TokenError::DecimalsTooLarge
    );
}

/// The Soroban `test_zero_allowance`: `transfer_from` with a zero amount
/// succeeds without an allowance. An allowance amount is a `Balance`, so the
/// zero spend writes nothing and creates no entry.
pub fn zero_transfer_from_needs_no_allowance(
    env: &TestEnvironmentHandle,
    contract_hash: &SHA256Hash,
) {
    let token = create_token(env, contract_hash, "admin");

    transfer_from(env, token, "spender", "from", "spender", 0).assert_success();
    assert_eq!(allowance(env, token, "from", "spender"), 0);
}

/// An allowance stops being spendable after its expiry block. Soroban's
/// allowances expire too, but its tests do not show it.
pub fn allowance_expires(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let token = create_token(env, contract_hash, "admin");
    mint(env, token, "admin", "user1", 1000).assert_success();

    // Expire at the block after this one.
    let user2 = user("user2");
    let until = act(env, "user1", move || {
        let until = BlockHeight::new(*get_block_height() + 1);
        ERC20AllowanceExpiryClient::new(&token).reset_allowance(&user2, until);
        ERC20Client::new(&token).adjust_allowance(&user2, 100);
        until
    })
    .assert_return_as::<BlockHeight>();

    assert_eq!(allowance(env, token, "user1", "user2"), 100);
    while act(env, "reader", get_block_height).assert_return_as::<BlockHeight>() <= until {}

    assert_eq!(allowance(env, token, "user1", "user2"), 0);
    let result = transfer_from(env, token, "user2", "user1", "user2", 1);
    assert_eq!(result.assert_abort_as::<ERC20Error>(), ERC20Error::TooLarge);
}

/// The SDK's ERC20 conformance suite: every `ERC20` operation and event,
/// checked against a model. Soroban has no equivalent test.
pub fn passes_erc20_conformance(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    thruput_erc20_native_test::test_erc20_contract(env.clone(), contract_hash);
}

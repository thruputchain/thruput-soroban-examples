use std::panic::UnwindSafe;
use thruput_sdk::*;
use thruput_token_controls_if::{Policy, TokenAdminClient, TokenBurnClient, TokenControlsError};
use thruput_token_if::{TokenAllowanceExpiryClient, TokenClient, TokenError};
use thruput_token_metadata_if::{Name, Symbol};
use token::InitializationError;

static NONCE: SHA256Hash = sha256_static!("TOKEN_NONCE");

/// The block through which test approvals stay spendable, like the Soroban
/// test's `live_until_ledger` of 200.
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

const OPEN_POLICY: Policy = Policy {
    auth_required: false,
    auth_revocable: false,
    clawback_enabled: false,
};

/// The admin deploys the token and initializes it with `TokenInit`, in one
/// transaction.
fn deploy_token(
    env: &TestEnvironmentHandle,
    contract_hash: &SHA256Hash,
    admin: &str,
    minter: &str,
    decimals: u32,
    policy: Policy,
) -> TransactResult {
    let hash = *contract_hash;
    let minter = user(minter);
    act(env, admin, move || {
        let token = deploy_contract(&NONCE, &hash);
        token::TokenInitClient::new(&token).initialize(
            &minter,
            Name::try_from("name").unwrap(),
            Symbol::try_from("symbol").unwrap(),
            decimals,
            policy,
        );
        token
    })
}

/// Like the Soroban test's `create_token`: 7 decimals, "name", "symbol". The
/// admin is also the minter.
fn create_token(
    env: &TestEnvironmentHandle,
    contract_hash: &SHA256Hash,
    admin: &str,
) -> ContractAddress {
    deploy_token(env, contract_hash, admin, admin, 7, OPEN_POLICY).assert_return_as()
}

fn balance(env: &TestEnvironmentHandle, token: ContractAddress, owner: &str) -> i128 {
    let owner = user(owner);
    act(env, "reader", move || {
        TokenClient::new(&token).get_balance_of(&owner)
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
        TokenClient::new(&token).allowance(&owner, &spender)
    })
    .assert_return_as()
}

fn total_supply(env: &TestEnvironmentHandle, token: ContractAddress) -> i128 {
    act(env, "reader", move || {
        TokenClient::new(&token).total_supply()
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
        thruput_token_if::TokenMintClient::new(&token).mint(&to, amount)
    })
}

/// Soroban's `approve(from, spender, amount, live_until_ledger)`: an absolute,
/// expiring allowance. On Thruput, `reset_allowance` sets it to zero with an
/// expiry, then `adjust_allowance` adds the amount, in one transaction. An
/// approval of zero is `delete_allowance`, which also frees the storage.
fn approve(
    env: &TestEnvironmentHandle,
    token: ContractAddress,
    from: &str,
    spender: &str,
    amount: i128,
) {
    let spender = user(spender);
    act(env, from, move || {
        if amount == 0 {
            TokenClient::new(&token).delete_allowance(&spender);
        } else {
            TokenAllowanceExpiryClient::new(&token)
                .reset_allowance(&spender, BlockHeight::new(EXPIRY));
            TokenClient::new(&token).adjust_allowance(&spender, amount);
        }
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
        TokenClient::new(&token).transfer(&to, amount)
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
        TokenClient::new(&token).transfer_from(&from, &to, amount)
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
        TokenAdminClient::new(&token).set_admin(&admin2)
    })
    .assert_success();

    // Increase to 500, then set to 0.
    approve(env, token, "user2", "user3", 500);
    assert_eq!(allowance(env, token, "user2", "user3"), 500);
    approve(env, token, "user2", "user3", 0);
    assert_eq!(allowance(env, token, "user2", "user3"), 0);
}

/// The admin and the minter are separate roles. The initializer sets both.
/// Only the minter can mint, and only the admin can change either role.
/// `set_admin` does not change the minter.
pub fn admin_and_minter_roles(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let token =
        deploy_token(env, contract_hash, "admin1", "minter1", 7, OPEN_POLICY).assert_return_as();
    let roles = move || {
        let token = TokenAdminClient::new(&token);
        (token.admin(), token.minter())
    };
    assert_eq!(
        act(env, "reader", roles).assert_return_as::<(ContractAddress, ContractAddress)>(),
        (user("admin1"), user("minter1"))
    );

    // Only the minter can mint, and only the admin can change roles.
    let result = mint(env, token, "admin1", "user1", 1000);
    assert_eq!(
        result.assert_abort_as::<TokenError>(),
        TokenError::MustBeContractOwner
    );
    mint(env, token, "minter1", "user1", 1000).assert_success();
    let admin2 = user("admin2");
    let result = act(env, "minter1", move || {
        TokenAdminClient::new(&token).set_admin(&admin2)
    });
    assert_eq!(
        result.assert_abort_as::<TokenControlsError>(),
        TokenControlsError::Unauthorized
    );

    // The new admin takes over role changes. minter1 is still the minter.
    act(env, "admin1", move || {
        TokenAdminClient::new(&token).set_admin(&admin2)
    })
    .assert_success();
    assert_eq!(
        act(env, "reader", roles).assert_return_as::<(ContractAddress, ContractAddress)>(),
        (user("admin2"), user("minter1"))
    );
    let result = act(env, "admin1", move || {
        TokenAdminClient::new(&token).set_minter(&admin2)
    });
    assert_eq!(
        result.assert_abort_as::<TokenControlsError>(),
        TokenControlsError::Unauthorized
    );

    // The new admin makes itself the minter.
    act(env, "admin2", move || {
        TokenAdminClient::new(&token).set_minter(&admin2)
    })
    .assert_success();
    let result = mint(env, token, "minter1", "user1", 1000);
    assert_eq!(
        result.assert_abort_as::<TokenError>(),
        TokenError::MustBeContractOwner
    );
    mint(env, token, "admin2", "user1", 1000).assert_success();
    assert_eq!(balance(env, token, "user1"), 2000);
}

/// Only the open policy is supported: holder authorization and clawback are
/// not, as in the Soroban example.
pub fn refuses_issuer_policy(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let policy = Policy {
        auth_required: true,
        ..OPEN_POLICY
    };
    let result = deploy_token(env, contract_hash, "admin", "admin", 7, policy);
    assert_eq!(
        result.assert_abort_as::<TokenControlsError>(),
        TokenControlsError::InvalidPolicy
    );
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
        TokenBurnClient::new(&token).burn_from(&user1, 500)
    })
    .assert_success();
    assert_eq!(allowance(env, token, "user1", "user2"), 0);
    assert_eq!(balance(env, token, "user1"), 500);
    assert_eq!(balance(env, token, "user2"), 0);
    assert_eq!(total_supply(env, token), 500);

    act(env, "user1", move || TokenBurnClient::new(&token).burn(500)).assert_success();
    assert_eq!(balance(env, token, "user1"), 0);
    assert_eq!(balance(env, token, "user2"), 0);
    assert_eq!(total_supply(env, token), 0);
}

/// The Soroban `transfer_insufficient_balance`: the transfer throws
/// `TokenError::TooLarge`.
pub fn refuses_insufficient_balance(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let token = create_token(env, contract_hash, "admin");
    mint(env, token, "admin", "user1", 1000).assert_success();

    let result = transfer(env, token, "user1", "user2", 1001);
    assert_eq!(result.assert_abort_as::<TokenError>(), TokenError::TooLarge);
    assert_eq!(balance(env, token, "user1"), 1000);
}

/// The Soroban `transfer_from_insufficient_allowance`: the transfer throws
/// `TokenError::TooLarge`.
pub fn refuses_insufficient_allowance(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let token = create_token(env, contract_hash, "admin");
    mint(env, token, "admin", "user1", 1000).assert_success();
    approve(env, token, "user1", "user3", 100);
    assert_eq!(allowance(env, token, "user1", "user3"), 100);

    let result = transfer_from(env, token, "user3", "user1", "user2", 101);
    assert_eq!(result.assert_abort_as::<TokenError>(), TokenError::TooLarge);
    assert_eq!(allowance(env, token, "user1", "user3"), 100);
}

/// The Soroban `decimal_is_over_eighteen`: initializing with 19 decimals
/// throws `InitializationError::DecimalsTooLarge`.
pub fn refuses_more_than_eighteen_decimals(
    env: &TestEnvironmentHandle,
    contract_hash: &SHA256Hash,
) {
    let result = deploy_token(env, contract_hash, "admin", "admin", 19, OPEN_POLICY);
    assert_eq!(
        result.assert_abort_as::<InitializationError>(),
        InitializationError::DecimalsTooLarge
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
        TokenAllowanceExpiryClient::new(&token).reset_allowance(&user2, until);
        TokenClient::new(&token).adjust_allowance(&user2, 100);
        until
    })
    .assert_return_as::<BlockHeight>();

    assert_eq!(allowance(env, token, "user1", "user2"), 100);
    while act(env, "reader", get_block_height).assert_return_as::<BlockHeight>() <= until {}

    assert_eq!(allowance(env, token, "user1", "user2"), 0);
    let result = transfer_from(env, token, "user2", "user1", "user2", 1);
    assert_eq!(result.assert_abort_as::<TokenError>(), TokenError::TooLarge);
}

/// Run the SDK's funded checks as a holder with no mint authority.
pub fn passes_token_conformance(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let token = create_token(env, contract_hash, "admin");
    mint(env, token, "admin", "holder", 100).assert_success();
    let result = act(env, "holder", move || {
        thruput_token_native_test::token_funded_test(&token, 100, 100).events
    });
    let expected: Vec<thruput_token_if::StdTokenEvent> = result.assert_return_as();
    thruput_token_native_test::check_events(&expected, result.events());
}

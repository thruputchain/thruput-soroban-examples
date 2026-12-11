use mint_lock::{ContractClient as MintLockClient, Error, MinterConfig, MinterStats};
use std::panic::UnwindSafe;
use thruput_erc20_controls_if::{ERC20AdminClient, Policy};
use thruput_erc20_if::ERC20Client;
use thruput_erc20_metadata_if::{Name, Symbol};
use thruput_sdk::*;

static MINT_LOCK_NONCE: SHA256Hash = sha256_static!("MINT_LOCK_NONCE");
static TOKEN_NONCE: SHA256Hash = sha256_static!("TOKEN_NONCE");

/// An epoch longer than any test, as in the Soroban test.
const LONG_EPOCH: u32 = 10_000;

/// An epoch short enough for a test to reach the next one.
const SHORT_EPOCH: u32 = 20;

/// The contracts under test.
#[derive(Clone, Copy)]
struct Contracts {
    mint_lock: ContractAddress,
    token: ContractAddress,
}

fn user(name: &str) -> ContractAddress {
    ContractAddress::named(name)
}

/// `caller` runs `f` in one transaction, in the current block.
fn submit<T: WriteXDR>(
    env: &TestEnvironmentHandle,
    caller: &str,
    f: impl FnOnce() -> T + UnwindSafe,
) -> TransactResult {
    let caller = user(caller);
    env.transact(|tx| tx.call(&caller).run(f))
}

/// `caller` runs `f` in one transaction. The block is then committed, so the
/// next transaction sees the result.
fn act<T: WriteXDR>(
    env: &TestEnvironmentHandle,
    caller: &str,
    f: impl FnOnce() -> T + UnwindSafe,
) -> TransactResult {
    let result = submit(env, caller, f);
    env.advance_block();
    result
}

/// The admin deploys the mint-lock contract and a token, in one transaction.
/// The mint-lock contract is the token's minter, as Soroban's test makes it
/// the Stellar Asset Contract's admin.
fn deploy(
    env: &TestEnvironmentHandle,
    mint_lock_hash: SHA256Hash,
    token_hash: SHA256Hash,
) -> Contracts {
    let admin = user("admin");
    let (mint_lock, token) = act(env, "admin", move || {
        let mint_lock = deploy_contract(&MINT_LOCK_NONCE, &mint_lock_hash);
        MintLockClient::new(&mint_lock).initialize(&admin);

        let token = deploy_contract(&TOKEN_NONCE, &token_hash);
        ERC20AdminClient::new(&token).initialize(
            &mint_lock,
            Name::try_from("name").unwrap(),
            Symbol::try_from("symbol").unwrap(),
            7,
            Policy {
                auth_required: false,
                auth_revocable: false,
                clawback_enabled: false,
            },
        );
        (mint_lock, token)
    })
    .assert_return_as::<(ContractAddress, ContractAddress)>();
    Contracts { mint_lock, token }
}

/// `minter` mints `amount` to `to` through the mint-lock contract, in the
/// current block.
fn submit_mint(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    minter: &str,
    to: &str,
    amount: i128,
) -> TransactResult {
    let to = user(to);
    submit(env, minter, move || {
        MintLockClient::new(&contracts.mint_lock).mint(&contracts.token, &to, amount)
    })
}

fn mint(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    minter: &str,
    to: &str,
    amount: i128,
) -> TransactResult {
    let result = submit_mint(env, contracts, minter, to, amount);
    env.advance_block();
    result
}

fn set_minter(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    caller: &str,
    minter: &str,
    config: MinterConfig,
) -> TransactResult {
    let minter = user(minter);
    act(env, caller, move || {
        MintLockClient::new(&contracts.mint_lock).set_minter(&contracts.token, &minter, config)
    })
}

/// The minter's config, the current epoch, and the current epoch's stats.
fn minter(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    minter: &str,
) -> (MinterConfig, u64, MinterStats) {
    let minter = user(minter);
    act(env, "reader", move || {
        MintLockClient::new(&contracts.mint_lock).minter(&contracts.token, &minter)
    })
    .assert_return_as()
}

fn balance(env: &TestEnvironmentHandle, contracts: Contracts, owner: &str) -> i128 {
    let owner = user(owner);
    act(env, "reader", move || {
        ERC20Client::new(&contracts.token).get_balance_of(&owner)
    })
    .assert_return_as()
}

fn block_height(env: &TestEnvironmentHandle) -> u64 {
    act(env, "reader", get_block_height)
        .assert_return_as::<BlockHeight>()
        .cast_unsigned()
}

/// Advances until the next transaction is the first in an epoch of
/// `epoch_length` blocks. Returns that epoch.
fn wait_for_epoch_start(env: &TestEnvironmentHandle, epoch_length: u32) -> u64 {
    let epoch_length = u64::from(epoch_length);
    loop {
        // `block_height` runs in one block, and the next transaction runs in
        // the one after it.
        let next = block_height(env) + 1;
        if next.is_multiple_of(epoch_length) {
            return next / epoch_length;
        }
    }
}

fn config(limit: i128, epoch_length: u32) -> MinterConfig {
    MinterConfig {
        limit,
        epoch_length,
    }
}

// Both test entry points call these functions with their registered contracts.

/// The Soroban `test`: the admin can always mint, and an authorized minter
/// can mint within its limit. Each call is made by the address that Soroban's
/// test authorizes with `mock_auths`.
pub fn mints_within_limit(
    env: &TestEnvironmentHandle,
    mint_lock_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = deploy(env, mint_lock_hash, token_hash);

    // The admin can always mint.
    mint(env, contracts, "admin", "user1", 123).assert_success();
    assert_eq!(balance(env, contracts, "user1"), 123);

    // An authorized minter can mint.
    set_minter(env, contracts, "admin", "minter", config(100, LONG_EPOCH)).assert_success();
    mint(env, contracts, "minter", "user2", 97).assert_success();
    assert_eq!(balance(env, contracts, "user2"), 97);

    let epoch = block_height(env) / u64::from(LONG_EPOCH);
    assert_eq!(
        minter(env, contracts, "minter"),
        (
            config(100, LONG_EPOCH),
            epoch,
            MinterStats { consumed_limit: 97 }
        )
    );
}

/// The Soroban `test_disallow_negative`: neither the admin nor a minter can
/// mint a negative amount. Soroban's test uses a token that does nothing;
/// this one uses the real token.
pub fn refuses_negative_amounts(
    env: &TestEnvironmentHandle,
    mint_lock_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = deploy(env, mint_lock_hash, token_hash);

    let result = mint(env, contracts, "admin", "user1", -123);
    assert_eq!(result.assert_abort_as::<Error>(), Error::NegativeAmount);

    set_minter(env, contracts, "admin", "minter", config(100, 17_820)).assert_success();
    let result = mint(env, contracts, "minter", "user2", -1000);
    assert_eq!(result.assert_abort_as::<Error>(), Error::NegativeAmount);

    let (_, _, stats) = minter(env, contracts, "minter");
    assert_eq!(stats, MinterStats { consumed_limit: 0 });
}

/// Only the admin can change the admin or a minter, and only a configured
/// minter can mint. A minter cannot mint more than its limit in an epoch, and
/// gets its full limit again in the next epoch. Soroban's tests do not show
/// these.
pub fn enforces_roles_and_limits(
    env: &TestEnvironmentHandle,
    mint_lock_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = deploy(env, mint_lock_hash, token_hash);

    let result = set_minter(env, contracts, "minter", "minter", config(100, SHORT_EPOCH));
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotAuthorized);
    let minter_address = user("minter");
    let result = act(env, "minter", move || {
        MintLockClient::new(&contracts.mint_lock).set_admin(&minter_address)
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotAuthorized);
    let result = mint(env, contracts, "minter", "user1", 1);
    assert_eq!(
        result.assert_abort_as::<Error>(),
        Error::NotAuthorizedMinter
    );

    // These steps all happen in one epoch.
    wait_for_epoch_start(env, SHORT_EPOCH);
    set_minter(env, contracts, "admin", "minter", config(100, SHORT_EPOCH)).assert_success();
    mint(env, contracts, "minter", "user1", 60).assert_success();
    let result = mint(env, contracts, "minter", "user1", 41);
    assert_eq!(
        result.assert_abort_as::<Error>(),
        Error::DailyLimitInsufficient
    );

    // A new limit keeps the epoch's usage.
    set_minter(env, contracts, "admin", "minter", config(70, SHORT_EPOCH)).assert_success();
    let result = mint(env, contracts, "minter", "user1", 11);
    assert_eq!(
        result.assert_abort_as::<Error>(),
        Error::DailyLimitInsufficient
    );
    mint(env, contracts, "minter", "user1", 10).assert_success();

    // The next epoch has the full limit again.
    wait_for_epoch_start(env, SHORT_EPOCH);
    mint(env, contracts, "minter", "user1", 70).assert_success();
    assert_eq!(balance(env, contracts, "user1"), 140);
}

/// Mints by one minter in one block merge, as transfers from one balance do,
/// also when they are the first mints of an epoch. When together they go over
/// the limit, the runtime excludes the one that would, and the limit holds.
pub fn same_block_mints_merge_within_the_limit(
    env: &TestEnvironmentHandle,
    mint_lock_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = deploy(env, mint_lock_hash, token_hash);
    wait_for_epoch_start(env, SHORT_EPOCH);
    set_minter(env, contracts, "admin", "minter", config(100, SHORT_EPOCH)).assert_success();

    // Two mints in one block that the limit covers both land.
    submit_mint(env, contracts, "minter", "user1", 30).assert_success();
    submit_mint(env, contracts, "minter", "user2", 40).assert_success();
    env.advance_block();
    assert_eq!(minter(env, contracts, "minter").2.consumed_limit, 70);

    // Each mint fits the 30 left at the start of the block, but not both.
    submit_mint(env, contracts, "minter", "user1", 20).assert_success();
    submit_mint(env, contracts, "minter", "user2", 20).assert_commit_failed_nondeterministically();
    env.advance_block();
    assert_eq!(minter(env, contracts, "minter").2.consumed_limit, 90);

    // The same holds for the first mints of an epoch, which reset the limit.
    wait_for_epoch_start(env, SHORT_EPOCH);
    submit_mint(env, contracts, "minter", "user1", 60).assert_success();
    submit_mint(env, contracts, "minter", "user2", 50).assert_commit_failed_nondeterministically();
    env.advance_block();
    assert_eq!(minter(env, contracts, "minter").2.consumed_limit, 60);

    // Two first mints of an epoch that the limit covers both land.
    wait_for_epoch_start(env, SHORT_EPOCH);
    submit_mint(env, contracts, "minter", "user1", 20).assert_success();
    submit_mint(env, contracts, "minter", "user2", 30).assert_success();
    env.advance_block();
    assert_eq!(minter(env, contracts, "minter").2.consumed_limit, 50);

    assert_eq!(balance(env, contracts, "user1"), 130);
    assert_eq!(balance(env, contracts, "user2"), 70);
}

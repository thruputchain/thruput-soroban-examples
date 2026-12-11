use liquidity_pool::{Error, LiquidityPoolClient};
use std::panic::UnwindSafe;
use thruput_erc20_controls_if::{ERC20AdminClient, Policy};
use thruput_erc20_if::ERC20Client;
use thruput_erc20_metadata_if::{Name, Symbol};
use thruput_sdk::*;

static POOL_NONCE: SHA256Hash = sha256_static!("POOL_NONCE");
static TOKEN1_NONCE: SHA256Hash = sha256_static!("TOKEN1_NONCE");
static TOKEN2_NONCE: SHA256Hash = sha256_static!("TOKEN2_NONCE");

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

/// `token_admin` deploys a token port, with itself as the minter.
fn deploy_token(nonce: &SHA256Hash, token_hash: &SHA256Hash) -> ContractAddress {
    let token = deploy_contract(nonce, token_hash);
    ERC20AdminClient::new(&token).initialize(
        &user("token_admin"),
        Name::try_from("name").unwrap(),
        Symbol::try_from("symbol").unwrap(),
        7,
        Policy {
            auth_required: false,
            auth_revocable: false,
            clawback_enabled: false,
        },
    );
    token
}

/// The pool and its two tokens.
#[derive(Clone, Copy)]
struct Contracts {
    pool: ContractAddress,
    token_a: ContractAddress,
    token_b: ContractAddress,
}

/// Like the Soroban test: two tokens, `minted` of each for user1 and user2,
/// and a pool for the pair, deployed and initialized in one transaction. The
/// pool needs `token_a < token_b`, so the tokens are sorted.
fn setup(
    env: &TestEnvironmentHandle,
    pool_hash: SHA256Hash,
    token_hash: SHA256Hash,
    minted: i128,
) -> Contracts {
    let (pool, token_a, token_b) = act(env, "token_admin", move || {
        let token1 = deploy_token(&TOKEN1_NONCE, &token_hash);
        let token2 = deploy_token(&TOKEN2_NONCE, &token_hash);
        let (token_a, token_b) = (token1.min(token2), token1.max(token2));
        for owner in ["user1", "user2"] {
            ERC20Client::new(&token_a).mint(&user(owner), minted);
            ERC20Client::new(&token_b).mint(&user(owner), minted);
        }

        let pool = deploy_contract(&POOL_NONCE, &pool_hash);
        LiquidityPoolClient::new(&pool).initialize(&token_a, &token_b);
        (pool, token_a, token_b)
    })
    .assert_return_as::<(ContractAddress, ContractAddress, ContractAddress)>();
    Contracts {
        pool,
        token_a,
        token_b,
    }
}

/// `owner` gives the pool allowances of the desired amounts, deposits, and
/// deletes what is left of the allowances, in one transaction.
fn deposit(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    owner: &str,
    (desired_a, min_a): (i128, i128),
    (desired_b, min_b): (i128, i128),
) -> TransactResult {
    act(env, owner, move || {
        let (token_a, token_b) = (
            ERC20Client::new(&contracts.token_a),
            ERC20Client::new(&contracts.token_b),
        );
        token_a.adjust_allowance(&contracts.pool, desired_a);
        token_b.adjust_allowance(&contracts.pool, desired_b);
        LiquidityPoolClient::new(&contracts.pool).deposit(desired_a, min_a, desired_b, min_b);
        token_a.delete_allowance(&contracts.pool);
        token_b.delete_allowance(&contracts.pool);
    })
}

/// `owner` gives the pool an allowance of `in_max` of the token it sells,
/// swaps, and deletes what is left of the allowance, in one transaction, in
/// the current block.
fn submit_swap(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    owner: &str,
    buy_a: bool,
    out: i128,
    in_max: i128,
) -> TransactResult {
    submit(env, owner, move || {
        let sell_token = if buy_a {
            contracts.token_b
        } else {
            contracts.token_a
        };
        let sell_token = ERC20Client::new(&sell_token);
        sell_token.adjust_allowance(&contracts.pool, in_max);
        LiquidityPoolClient::new(&contracts.pool).swap(buy_a, out, in_max);
        sell_token.delete_allowance(&contracts.pool);
    })
}

fn swap(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    owner: &str,
    buy_a: bool,
    out: i128,
    in_max: i128,
) -> TransactResult {
    let result = submit_swap(env, contracts, owner, buy_a, out, in_max);
    env.advance_block();
    result
}

fn withdraw(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    owner: &str,
    share_amount: i128,
    min_a: i128,
    min_b: i128,
) -> TransactResult {
    act(env, owner, move || {
        LiquidityPoolClient::new(&contracts.pool).withdraw(share_amount, min_a, min_b)
    })
}

/// Both tokens' balances of `owner`: (token A, token B).
fn balances(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    owner: ContractAddress,
) -> (i128, i128) {
    act(env, "reader", move || {
        (
            ERC20Client::new(&contracts.token_a).get_balance_of(&owner),
            ERC20Client::new(&contracts.token_b).get_balance_of(&owner),
        )
    })
    .assert_return_as()
}

fn shares(env: &TestEnvironmentHandle, contracts: Contracts, owner: &str) -> i128 {
    let owner = user(owner);
    act(env, "reader", move || {
        LiquidityPoolClient::new(&contracts.pool).balance_shares(&owner)
    })
    .assert_return_as()
}

fn reserves(env: &TestEnvironmentHandle, contracts: Contracts) -> (i128, i128) {
    act(env, "reader", move || {
        LiquidityPoolClient::new(&contracts.pool).get_reserves()
    })
    .assert_return_as()
}

/// The allowances that `owner` has left with the pool: (token A, token B).
fn allowances(env: &TestEnvironmentHandle, contracts: Contracts, owner: &str) -> (i128, i128) {
    let owner = user(owner);
    act(env, "reader", move || {
        (
            ERC20Client::new(&contracts.token_a).allowance(&owner, &contracts.pool),
            ERC20Client::new(&contracts.token_b).allowance(&owner, &contracts.pool),
        )
    })
    .assert_return_as()
}

// Both test entry points call these functions with their registered contracts.

/// The Soroban `test`: deposit, swap, and withdraw. Each call is made by the
/// address that Soroban's test checks with `env.auths()`.
pub fn deposits_swaps_and_withdraws(
    env: &TestEnvironmentHandle,
    pool_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, pool_hash, token_hash, 1000);
    let (user1, pool) = (user("user1"), contracts.pool);

    deposit(env, contracts, "user1", (100, 100), (100, 100)).assert_success();
    assert_eq!(shares(env, contracts, "user1"), 100);
    assert_eq!(balances(env, contracts, user1), (900, 900));
    assert_eq!(balances(env, contracts, pool), (100, 100));

    // Buy 49 of token B for at most 100 of token A. The pool takes 97.
    swap(env, contracts, "user1", false, 49, 100).assert_success();
    assert_eq!(balances(env, contracts, user1), (803, 949));
    assert_eq!(balances(env, contracts, pool), (197, 51));
    // The swap deleted the rest of its allowance.
    assert_eq!(allowances(env, contracts, "user1"), (0, 0));

    withdraw(env, contracts, "user1", 100, 197, 51).assert_success();
    assert_eq!(balances(env, contracts, user1), (1000, 1000));
    assert_eq!(shares(env, contracts, "user1"), 0);
    assert_eq!(balances(env, contracts, pool), (0, 0));
    assert_eq!(reserves(env, contracts), (0, 0));
}

/// The Soroban `deposit_amount_zero_should_panic`.
pub fn refuses_zero_deposit(
    env: &TestEnvironmentHandle,
    pool_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, pool_hash, token_hash, 1000);

    let result = deposit(env, contracts, "user1", (1, 0), (0, 0));
    assert_eq!(result.assert_abort_as::<Error>(), Error::AmountsNotPositive);
}

/// The Soroban `swap_reserve_one_nonzero_other_zero`: a token sent straight
/// to the pool cannot make one reserve nonzero and the other zero.
pub fn refuses_swap_from_empty_pool(
    env: &TestEnvironmentHandle,
    pool_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, pool_hash, token_hash, 1000);
    act(env, "user1", move || {
        ERC20Client::new(&contracts.token_b).transfer(&contracts.pool, 1)
    })
    .assert_success();

    let result = swap(env, contracts, "user1", false, 1, 1);
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotEnoughToBuy);
    assert_eq!(reserves(env, contracts), (0, 0));
}

/// A caller can withdraw only their own shares. Soroban's tests do not show
/// this.
pub fn refuses_withdrawal_without_shares(
    env: &TestEnvironmentHandle,
    pool_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, pool_hash, token_hash, 1000);
    deposit(env, contracts, "user1", (100, 100), (100, 100)).assert_success();

    let result = withdraw(env, contracts, "user2", 1, 0, 0);
    assert_eq!(result.assert_abort_as::<Error>(), Error::InsufficientShares);
    let result = withdraw(env, contracts, "user1", 101, 0, 0);
    assert_eq!(result.assert_abort_as::<Error>(), Error::InsufficientShares);
    assert_eq!(balances(env, contracts, contracts.pool), (100, 100));
}

/// Every deposit, swap, and withdrawal prices against the reserves at the
/// start of the block, so only one of them lands in each block. The next
/// block prices against the new reserves.
pub fn one_pool_change_per_block(
    env: &TestEnvironmentHandle,
    pool_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, pool_hash, token_hash, 1000);
    deposit(env, contracts, "user1", (100, 100), (100, 100)).assert_success();
    // A second deposit at the pool's ratio mints shares in proportion.
    deposit(env, contracts, "user2", (100, 100), (100, 100)).assert_success();
    assert_eq!(shares(env, contracts, "user2"), 100);

    // Each swap alone is valid, but only one lands in the block.
    submit_swap(env, contracts, "user1", false, 49, 100).assert_success();
    submit_swap(env, contracts, "user2", false, 49, 100)
        .assert_commit_failed_nondeterministically();
    env.advance_block();
    assert_eq!(reserves(env, contracts), (266, 151));

    // In the next block, the same swap costs 129 instead of 66, because the
    // first one moved the price.
    swap(env, contracts, "user2", false, 49, 200).assert_success();
    assert_eq!(reserves(env, contracts), (395, 102));
}

/// Large amounts: the first deposit's `balance_a * balance_b` does not fit
/// in an `i128`, but the pool computes its square root in 256 bits, so the
/// deposit succeeds with exact shares. A swap on this pool needs
/// `reserve * 1000`, which does not fit, so it throws `Error::Overflow`. The
/// guest does not check overflow by default, so with plain `*` the guest
/// would mint a wrapped number of shares instead.
pub fn handles_large_amounts(
    env: &TestEnvironmentHandle,
    pool_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let large = 1 << 120;
    let contracts = setup(env, pool_hash, token_hash, large);

    deposit(env, contracts, "user1", (large, large), (large, large)).assert_success();
    assert_eq!(shares(env, contracts, "user1"), large);
    assert_eq!(reserves(env, contracts), (large, large));

    let result = swap(env, contracts, "user2", false, 1, large);
    assert_eq!(result.assert_abort_as::<Error>(), Error::Overflow);
    assert_eq!(reserves(env, contracts), (large, large));
}

/// Large, unequal reserves: the swap's amounts fit in an `i128`, but the
/// product of the two scaled reserves in the invariant check does not fit in
/// 256 bits. The swap throws `Error::Overflow`. With a plain `*`, the guest
/// would compare wrapped products.
pub fn invariant_overflow(
    env: &TestEnvironmentHandle,
    pool_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let (reserve_a, reserve_b) = (1 << 116, 1 << 120);
    let contracts = setup(env, pool_hash, token_hash, 1 << 121);
    deposit(
        env,
        contracts,
        "user1",
        (reserve_a, reserve_a),
        (reserve_b, reserve_b),
    )
    .assert_success();

    // Buying 7/8 of reserve B costs about 7 times reserve A.
    let result = swap(env, contracts, "user2", false, 7 << 117, 1 << 121);
    assert_eq!(result.assert_abort_as::<Error>(), Error::Overflow);
    assert_eq!(reserves(env, contracts), (reserve_a, reserve_b));
}

/// A deposit that is too small for one share is refused, and moves no
/// tokens. Soroban's pool accepts it: the depositor pays and gets no shares.
pub fn refuses_a_deposit_for_no_shares(
    env: &TestEnvironmentHandle,
    pool_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, pool_hash, token_hash, 1000);
    deposit(env, contracts, "user1", (2, 2), (3, 3)).assert_success();
    assert_eq!(shares(env, contracts, "user1"), 2);

    let result = deposit(env, contracts, "user2", (1, 1), (1, 1));
    assert_eq!(result.assert_abort_as::<Error>(), Error::NoSharesMinted);
    assert_eq!(reserves(env, contracts), (2, 3));
}

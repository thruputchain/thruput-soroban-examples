use single_offer::{Error, Offer, SingleOfferClient};
use std::panic::UnwindSafe;
use thruput_erc20_controls_if::{ERC20AdminClient, Policy};
use thruput_erc20_if::ERC20Client;
use thruput_erc20_metadata_if::{Name, Symbol};
use thruput_sdk::*;

static OFFER_NONCE: SHA256Hash = sha256_static!("OFFER_NONCE");
static SELL_TOKEN_NONCE: SHA256Hash = sha256_static!("SELL_TOKEN_NONCE");
static BUY_TOKEN_NONCE: SHA256Hash = sha256_static!("BUY_TOKEN_NONCE");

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

/// The offer contract and its two tokens.
#[derive(Clone, Copy)]
struct Contracts {
    offer: ContractAddress,
    sell_token: ContractAddress,
    buy_token: ContractAddress,
}

/// Like the Soroban test: two tokens, 1000 sell tokens for the seller and
/// 1000 buy tokens for each buyer, and an offer that the seller deploys and
/// creates at `sell_price` to `buy_price`.
fn setup(
    env: &TestEnvironmentHandle,
    offer_hash: SHA256Hash,
    token_hash: SHA256Hash,
    sell_price: u32,
    buy_price: u32,
) -> Contracts {
    let (sell_token, buy_token) = act(env, "token_admin", move || {
        let sell_token = deploy_token(&SELL_TOKEN_NONCE, &token_hash);
        let buy_token = deploy_token(&BUY_TOKEN_NONCE, &token_hash);
        ERC20Client::new(&sell_token).mint(&user("seller"), 1000);
        for buyer in ["buyer", "buyer1", "buyer2"] {
            ERC20Client::new(&buy_token).mint(&user(buyer), 1000);
        }
        (sell_token, buy_token)
    })
    .assert_return_as::<(ContractAddress, ContractAddress)>();

    let offer = act(env, "seller", move || {
        let offer = deploy_contract(&OFFER_NONCE, &offer_hash);
        SingleOfferClient::new(&offer).create(&sell_token, &buy_token, sell_price, buy_price);
        offer
    })
    .assert_return_as::<ContractAddress>();

    Contracts {
        offer,
        sell_token,
        buy_token,
    }
}

/// `buyer` gives the offer an allowance of `buy_token_amount` and trades it,
/// in one transaction, in the current block.
fn submit_trade(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    buyer: &str,
    buy_token_amount: i128,
    min_sell_token_amount: i128,
) -> TransactResult {
    submit(env, buyer, move || {
        ERC20Client::new(&contracts.buy_token).adjust_allowance(&contracts.offer, buy_token_amount);
        SingleOfferClient::new(&contracts.offer).trade(buy_token_amount, min_sell_token_amount);
    })
}

fn trade(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    buyer: &str,
    buy_token_amount: i128,
    min_sell_token_amount: i128,
) -> TransactResult {
    let result = submit_trade(
        env,
        contracts,
        buyer,
        buy_token_amount,
        min_sell_token_amount,
    );
    env.advance_block();
    result
}

fn transfer(
    env: &TestEnvironmentHandle,
    token: ContractAddress,
    from: &str,
    to: ContractAddress,
    amount: i128,
) {
    act(env, from, move || {
        ERC20Client::new(&token).transfer(&to, amount)
    })
    .assert_success();
}

fn withdraw(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    caller: &str,
    amount: i128,
) -> TransactResult {
    act(env, caller, move || {
        SingleOfferClient::new(&contracts.offer).withdraw(&contracts.sell_token, amount)
    })
}

fn submit_update_price(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    caller: &str,
    sell_price: u32,
    buy_price: u32,
) -> TransactResult {
    submit(env, caller, move || {
        SingleOfferClient::new(&contracts.offer).update_price(sell_price, buy_price)
    })
}

fn update_price(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    caller: &str,
    sell_price: u32,
    buy_price: u32,
) -> TransactResult {
    let result = submit_update_price(env, contracts, caller, sell_price, buy_price);
    env.advance_block();
    result
}

fn balance(env: &TestEnvironmentHandle, token: ContractAddress, owner: ContractAddress) -> i128 {
    act(env, "reader", move || {
        ERC20Client::new(&token).get_balance_of(&owner)
    })
    .assert_return_as()
}

/// Both tokens' balances of `owner`: (sell token, buy token).
fn balances(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    owner: ContractAddress,
) -> (i128, i128) {
    (
        balance(env, contracts.sell_token, owner),
        balance(env, contracts.buy_token, owner),
    )
}

// Both test entry points call these functions with their registered contracts.

/// The Soroban `test`: create, deposit, trade, withdraw, update the price,
/// and trade again. Each call is made by the address that Soroban's test
/// checks with `env.auths()`.
pub fn trades(env: &TestEnvironmentHandle, offer_hash: SHA256Hash, token_hash: SHA256Hash) {
    // The price is 1 sell token for 2 buy tokens.
    let contracts = setup(env, offer_hash, token_hash, 1, 2);
    let (seller, buyer, offer) = (user("seller"), user("buyer"), contracts.offer);

    // The seller deposits 100 sell tokens in the offer.
    transfer(env, contracts.sell_token, "seller", offer, 100);

    // 20 buy tokens give 10 sell tokens, so a minimum of 11 is refused.
    let result = trade(env, contracts, "buyer", 20, 11);
    assert_eq!(result.assert_abort_as::<Error>(), Error::PriceTooLow);

    trade(env, contracts, "buyer", 20, 10).assert_success();
    assert_eq!(balances(env, contracts, seller), (900, 20));
    assert_eq!(balances(env, contracts, buyer), (10, 980));
    assert_eq!(balances(env, contracts, offer), (90, 0));

    // The seller withdraws 70 sell tokens.
    withdraw(env, contracts, "seller", 70).assert_success();
    assert_eq!(balances(env, contracts, seller), (970, 20));
    assert_eq!(balances(env, contracts, offer), (20, 0));

    // The price is now 1 sell token for 1 buy token.
    update_price(env, contracts, "seller", 1, 1).assert_success();
    trade(env, contracts, "buyer", 10, 9).assert_success();
    assert_eq!(balances(env, contracts, seller), (970, 30));
    assert_eq!(balances(env, contracts, buyer), (20, 970));
    assert_eq!(balances(env, contracts, offer), (10, 0));
}

/// Only the seller can withdraw or update the price, the offer is created
/// once, and a price cannot be zero. Soroban's test does not show these.
pub fn enforces_seller_and_prices(
    env: &TestEnvironmentHandle,
    offer_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, offer_hash, token_hash, 1, 2);
    transfer(env, contracts.sell_token, "seller", contracts.offer, 100);

    let result = withdraw(env, contracts, "buyer", 100);
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotSeller);
    let result = update_price(env, contracts, "buyer", 1, 1);
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotSeller);
    let result = update_price(env, contracts, "seller", 0, 1);
    assert_eq!(result.assert_abort_as::<Error>(), Error::ZeroPrice);

    let (sell_token, buy_token) = (contracts.sell_token, contracts.buy_token);
    let result = act(env, "buyer", move || {
        SingleOfferClient::new(&contracts.offer).create(&sell_token, &buy_token, 1, 1)
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::AlreadyCreated);

    let offer = act(env, "reader", move || {
        SingleOfferClient::new(&contracts.offer).get_offer()
    })
    .assert_return_as::<Offer>();
    assert_eq!(
        offer,
        Offer {
            seller: user("seller"),
            sell_token,
            buy_token,
            sell_price: 1,
            buy_price: 2,
        }
    );
    assert_eq!(balances(env, contracts, contracts.offer), (100, 0));
}

/// Trades by different buyers in one block merge: each one reads the offer
/// and moves tokens, and no trade writes the offer. When together they take
/// more sell tokens than the offer holds, the runtime excludes the one that
/// would overdraw.
pub fn same_block_trades_merge(
    env: &TestEnvironmentHandle,
    offer_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, offer_hash, token_hash, 1, 2);
    transfer(env, contracts.sell_token, "seller", contracts.offer, 100);

    submit_trade(env, contracts, "buyer1", 40, 20).assert_success();
    submit_trade(env, contracts, "buyer2", 40, 20).assert_success();
    env.advance_block();
    assert_eq!(balances(env, contracts, contracts.offer), (60, 0));
    assert_eq!(balances(env, contracts, user("seller")), (900, 80));

    // Each trade fits the 60 sell tokens left, but not both.
    submit_trade(env, contracts, "buyer1", 100, 50).assert_success();
    submit_trade(env, contracts, "buyer2", 100, 50).assert_commit_failed_nondeterministically();
    env.advance_block();
    assert_eq!(balances(env, contracts, contracts.offer), (10, 0));
    assert_eq!(balances(env, contracts, user("buyer1")), (70, 860));
    assert_eq!(balances(env, contracts, user("buyer2")), (20, 960));
}

/// A trade reads the offer from the block's snapshot, so a price update
/// applies from the next block. A trade in the same block as the update gets
/// the old price. `min_sell_token_amount` protects the buyer from any price
/// change.
pub fn price_update_applies_from_the_next_block(
    env: &TestEnvironmentHandle,
    offer_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, offer_hash, token_hash, 1, 2);
    transfer(env, contracts.sell_token, "seller", contracts.offer, 100);

    // The seller changes the price to 1:1, and in the same block a buyer
    // trades 20 buy tokens at the old price of 1:2.
    submit_update_price(env, contracts, "seller", 1, 1).assert_success();
    submit_trade(env, contracts, "buyer", 20, 10).assert_success();
    env.advance_block();
    assert_eq!(balances(env, contracts, user("buyer")), (10, 980));

    // In the next block, the new price applies.
    trade(env, contracts, "buyer", 20, 20).assert_success();
    assert_eq!(balances(env, contracts, user("buyer")), (30, 960));
}

/// A trade whose sell amount does not fit in an `i128` throws
/// `Error::Overflow`. Release guest builds do not check overflow, so with
/// plain `*` the guest would compute a wrapped amount instead.
pub fn refuses_trade_that_overflows(
    env: &TestEnvironmentHandle,
    offer_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    // The price is 2 sell tokens for 1 buy token.
    let contracts = setup(env, offer_hash, token_hash, 2, 1);

    let result = trade(env, contracts, "buyer", i128::MAX, 0);
    assert_eq!(result.assert_abort_as::<Error>(), Error::Overflow);
    assert_eq!(balances(env, contracts, user("buyer")), (0, 1000));
}

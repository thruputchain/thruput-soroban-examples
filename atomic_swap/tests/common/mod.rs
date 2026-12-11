use atomic_swap::{AtomicSwapContractClient, Error, SwapOrder};
use ed25519_dalek::{Signer, SigningKey};
use std::panic::UnwindSafe;
use thruput_domain_separator::SignedOp as SignedOpPreimage;
use thruput_erc20_controls_if::{ERC20AdminClient, Policy};
use thruput_erc20_if::ERC20Client;
use thruput_erc20_metadata_if::{Name, Symbol};
use thruput_sdk::types::transaction::Uniquifier;
use thruput_sdk::types::{Ed25519PublicKey, Ed25519Signature};
use thruput_sdk::*;
use thruput_signed_op::{Operation, SignedOpError};

static SWAP_NONCE: SHA256Hash = sha256_static!("SWAP_NONCE");
static TOKEN_A_NONCE: SHA256Hash = sha256_static!("TOKEN_A_NONCE");
static TOKEN_B_NONCE: SHA256Hash = sha256_static!("TOKEN_B_NONCE");

/// How many blocks an order stays valid after it is signed.
const HORIZON: i64 = 20;

fn user(name: &str) -> ContractAddress {
    ContractAddress::named(name)
}

/// Each party's signing key. In a real app, the party's wallet holds it and
/// signs with `signOperation`.
fn signing_key(party: &str) -> SigningKey {
    let mut seed = [0u8; 32];
    seed[..party.len()].copy_from_slice(party.as_bytes());
    SigningKey::from_bytes(&seed)
}

fn public_key(party: &str) -> Ed25519PublicKey {
    Ed25519PublicKey::from(signing_key(party).verifying_key().to_bytes())
}

/// The swap contract and its two tokens.
#[derive(Clone, Copy)]
struct Contracts {
    swap: ContractAddress,
    token_a: Address<ERC20Client>,
    token_b: Address<ERC20Client>,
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

/// Like the Soroban test: two tokens, 1000 of token A for `a` and 5000 of
/// token B for `b`, and the swap contract. `c` also has 5000 of token B.
fn setup(env: &TestEnvironmentHandle, swap_hash: SHA256Hash, token_hash: SHA256Hash) -> Contracts {
    let (swap, token_a, token_b) = act(env, "token_admin", move || {
        let token_a = deploy_token(&TOKEN_A_NONCE, &token_hash);
        let token_b = deploy_token(&TOKEN_B_NONCE, &token_hash);
        ERC20Client::new(&token_a).mint(&user("a"), 1000);
        ERC20Client::new(&token_b).mint(&user("b"), 5000);
        ERC20Client::new(&token_b).mint(&user("c"), 5000);
        (deploy_contract(&SWAP_NONCE, &swap_hash), token_a, token_b)
    })
    .assert_return_as::<(ContractAddress, ContractAddress, ContractAddress)>();
    Contracts {
        swap,
        token_a: token_a.into(),
        token_b: token_b.into(),
    }
}

/// `party`'s one-time setup, in one transaction: an allowance of `amount` of
/// `token` for the swap contract, and the key that signs its orders.
fn prepare(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    party: &str,
    token: Address<ERC20Client>,
    amount: i128,
) {
    let key = public_key(party);
    act(env, party, move || {
        token.client().adjust_allowance(&contracts.swap, amount);
        AtomicSwapContractClient::new(&contracts.swap).register_key(&key);
    })
    .assert_success();
}

/// The last block in which orders signed now can fill.
fn expiry(env: &TestEnvironmentHandle) -> BlockHeight {
    let height = act(env, "reader", get_block_height).assert_return_as::<BlockHeight>();
    BlockHeight::new(*height + HORIZON)
}

/// What `signer`'s wallet does off chain: sign `order` for the swap
/// contract. The signature covers the network, the swap contract, the order's
/// type and fields, and a nonce with an expiry, so it cannot be used anywhere
/// else or twice. Signing the same order with the same nonce and expiry again
/// gives the same signed order, as a resubmission would.
fn sign(
    contracts: Contracts,
    signer: &str,
    nonce: u64,
    expiry: BlockHeight,
    order: SwapOrder,
) -> (Operation<SwapOrder>, Ed25519Signature) {
    let preimage = SignedOpPreimage {
        network: thruput_sdk::test_network_hash(),
        verifying_contract: contracts.swap,
        uniquifier: Uniquifier {
            block_expiry_height: expiry,
            nonce,
        },
        body: &order,
    }
    .preimage()
    .unwrap();
    let operation = Operation {
        block_expiry_height: expiry,
        nonce,
        body: Encoded::new(&order).unwrap(),
    };
    let signature = signing_key(signer).sign(&preimage).to_bytes();
    (operation, Ed25519Signature::from(signature))
}

/// A signed order and the party it is submitted for.
type Signed = (&'static str, (Operation<SwapOrder>, Ed25519Signature));

/// `party` signs `terms` as its own order, with its own key.
fn order(
    contracts: Contracts,
    party: &'static str,
    nonce: u64,
    expiry: BlockHeight,
    terms: SwapOrder,
) -> Signed {
    let order = SwapOrder {
        party: user(party),
        ..terms
    };
    (party, sign(contracts, party, nonce, expiry, order))
}

/// `matcher` submits a swap of two signed orders, in the current block.
fn submit_swap(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    a: Signed,
    b: Signed,
) -> TransactResult {
    let (a, (order_a, signature_a)) = (user(a.0), a.1);
    let (b, (order_b, signature_b)) = (user(b.0), b.1);
    submit(env, "matcher", move || {
        AtomicSwapContractClient::new(&contracts.swap).swap(
            &a,
            order_a,
            &signature_a,
            &b,
            order_b,
            &signature_b,
        )
    })
}

fn swap(env: &TestEnvironmentHandle, contracts: Contracts, a: Signed, b: Signed) -> TransactResult {
    let result = submit_swap(env, contracts, a, b);
    env.advance_block();
    result
}

/// `owner`'s balances: (token A, token B).
fn balances(env: &TestEnvironmentHandle, contracts: Contracts, owner: &str) -> (i128, i128) {
    let owner = user(owner);
    act(env, "reader", move || {
        (
            contracts.token_a.client().get_balance_of(&owner),
            contracts.token_b.client().get_balance_of(&owner),
        )
    })
    .assert_return_as()
}

/// `a` gives up to 1000 of token A for at least 4500 of token B.
fn order_a(contracts: Contracts) -> SwapOrder {
    SwapOrder {
        party: user("a"),
        give_token: contracts.token_a,
        get_token: contracts.token_b,
        give_amount: 1000,
        min_get: 4500,
    }
}

/// `b` gives up to 5000 of token B for at least 950 of token A. Party `c`
/// uses the same terms.
fn order_b(contracts: Contracts) -> SwapOrder {
    SwapOrder {
        party: user("b"),
        give_token: contracts.token_b,
        get_token: contracts.token_a,
        give_amount: 5000,
        min_get: 950,
    }
}

/// The parties' setup for the Soroban test's amounts.
fn prepare_a_and_b(env: &TestEnvironmentHandle, contracts: Contracts) {
    prepare(env, contracts, "a", contracts.token_a, 1000);
    prepare(env, contracts, "b", contracts.token_b, 5000);
}

// Both test entry points call these functions with their registered contracts.

/// The Soroban `test_atomic_swap`: each party gets the least it accepts. A
/// matcher, who is neither party, submits the swap. Soroban's test checks
/// each party's authorization with `env.auths()`; here each party's signed
/// order is that authorization.
pub fn swaps(env: &TestEnvironmentHandle, swap_hash: SHA256Hash, token_hash: SHA256Hash) {
    let contracts = setup(env, swap_hash, token_hash);
    let expiry = expiry(env);
    prepare_a_and_b(env, contracts);

    let a = order(contracts, "a", 1, expiry, order_a(contracts));
    let b = order(contracts, "b", 2, expiry, order_b(contracts));
    swap(env, contracts, a, b).assert_success();

    assert_eq!(balances(env, contracts, "a"), (50, 4500));
    assert_eq!(balances(env, contracts, "b"), (950, 500));
}

/// An order signed with another key than the party's registered key is
/// refused, and nothing moves.
pub fn refuses_another_key(
    env: &TestEnvironmentHandle,
    swap_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, swap_hash, token_hash);
    let expiry = expiry(env);
    prepare_a_and_b(env, contracts);

    let a = (
        "a",
        sign(contracts, "mallory", 1, expiry, order_a(contracts)),
    );
    let b = order(contracts, "b", 2, expiry, order_b(contracts));
    let result = swap(env, contracts, a, b);
    assert_eq!(
        result.assert_abort_as::<SignedOpError>(),
        SignedOpError::InvalidSignature
    );
    assert_eq!(balances(env, contracts, "a"), (1000, 0));
}

/// A party with no registered key cannot be swapped.
pub fn refuses_unregistered_party(
    env: &TestEnvironmentHandle,
    swap_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, swap_hash, token_hash);
    let expiry = expiry(env);
    prepare(env, contracts, "a", contracts.token_a, 1000);

    let a = order(contracts, "a", 1, expiry, order_a(contracts));
    let b = order(contracts, "b", 2, expiry, order_b(contracts));
    let result = swap(env, contracts, a, b);
    assert_eq!(result.assert_abort_as::<Error>(), Error::KeyNotRegistered);
}

/// The Soroban preconditions: each side must give at least the other's
/// minimum, and the tokens must match.
pub fn refuses_unmatched_orders(
    env: &TestEnvironmentHandle,
    swap_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, swap_hash, token_hash);
    let expiry = expiry(env);
    prepare_a_and_b(env, contracts);

    let too_little = SwapOrder {
        give_amount: 4000,
        ..order_b(contracts)
    };
    let a = order(contracts, "a", 1, expiry, order_a(contracts));
    let b = order(contracts, "b", 2, expiry, too_little);
    let result = swap(env, contracts, a, b);
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotEnoughTokenB);

    let wrong_token = SwapOrder {
        get_token: contracts.token_b,
        ..order_b(contracts)
    };
    let a = order(contracts, "a", 3, expiry, order_a(contracts));
    let b = order(contracts, "b", 4, expiry, wrong_token);
    let result = swap(env, contracts, a, b);
    assert_eq!(result.assert_abort_as::<Error>(), Error::TokensDoNotMatch);
    assert_eq!(balances(env, contracts, "a"), (1000, 0));
}

/// A signed order fills once. Submitted again, it is refused, even with
/// enough allowance and balance for a second swap.
pub fn fills_an_order_once(
    env: &TestEnvironmentHandle,
    swap_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, swap_hash, token_hash);
    let expiry = expiry(env);
    prepare(env, contracts, "a", contracts.token_a, 1000);
    prepare(env, contracts, "b", contracts.token_b, 10_000);
    prepare(env, contracts, "c", contracts.token_b, 5000);

    let a = order(contracts, "a", 1, expiry, order_a(contracts));
    let b = order(contracts, "b", 2, expiry, order_b(contracts));
    swap(env, contracts, a, b).assert_success();

    let a = order(contracts, "a", 1, expiry, order_a(contracts));
    let c = order(contracts, "c", 3, expiry, order_b(contracts));
    let result = swap(env, contracts, a, c);
    assert_eq!(
        result.assert_abort_as::<SignedOpError>(),
        SignedOpError::AlreadyConsumed
    );
    assert_eq!(balances(env, contracts, "c"), (0, 5000));
}

/// Swaps with different orders in one block both land. One order in two
/// swaps in one block fills once: the second swap is excluded, even though
/// `a` has enough allowance and balance for both.
pub fn same_block_swaps(
    env: &TestEnvironmentHandle,
    swap_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, swap_hash, token_hash);
    let expiry = expiry(env);
    act(env, "token_admin", move || {
        contracts.token_a.client().mint(&user("a"), 1000)
    })
    .assert_success();
    prepare(env, contracts, "a", contracts.token_a, 2000);
    prepare(env, contracts, "b", contracts.token_b, 5000);
    prepare(env, contracts, "c", contracts.token_b, 5000);

    let a = order(contracts, "a", 1, expiry, order_a(contracts));
    let same_a = order(contracts, "a", 1, expiry, order_a(contracts));
    let b = order(contracts, "b", 2, expiry, order_b(contracts));
    let c = order(contracts, "c", 3, expiry, order_b(contracts));
    submit_swap(env, contracts, a, b).assert_success();
    submit_swap(env, contracts, same_a, c).assert_commit_failed_nondeterministically();
    env.advance_block();
    assert_eq!(balances(env, contracts, "a"), (1050, 4500));
    assert_eq!(balances(env, contracts, "c"), (0, 5000));

    // Two different pairs of orders in one block both land.
    let a = order(contracts, "a", 4, expiry, order_a(contracts));
    let c = order(contracts, "c", 5, expiry, order_b(contracts));
    submit_swap(env, contracts, a, c).assert_success();
    env.advance_block();
    assert_eq!(balances(env, contracts, "a"), (100, 9000));
}

/// A used order's record can be deleted once the order has expired, by
/// anyone. Before that, it cannot.
pub fn prunes_expired_orders(
    env: &TestEnvironmentHandle,
    swap_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, swap_hash, token_hash);
    let expiry = expiry(env);
    prepare_a_and_b(env, contracts);

    let a = order(contracts, "a", 1, expiry, order_a(contracts));
    let b = order(contracts, "b", 2, expiry, order_b(contracts));
    swap(env, contracts, a, b).assert_success();

    let prune = move || AtomicSwapContractClient::new(&contracts.swap).prune(&user("a"), expiry, 1);
    let result = act(env, "anyone", prune);
    assert_eq!(
        result.assert_abort_as::<SignedOpError>(),
        SignedOpError::NotYetExpired
    );

    while act(env, "reader", get_block_height).assert_return_as::<BlockHeight>() <= expiry {}
    act(env, "anyone", prune).assert_success();
}

/// Each party has its own nonces. Two parties that both count from 1 do not
/// collide, and an address with no tokens cannot cancel another party's
/// order by using its nonce first.
pub fn nonces_are_per_party(
    env: &TestEnvironmentHandle,
    swap_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, swap_hash, token_hash);
    let expiry = expiry(env);
    prepare_a_and_b(env, contracts);
    for attacker in ["mallory", "mallet"] {
        let key = public_key(attacker);
        act(env, attacker, move || {
            AtomicSwapContractClient::new(&contracts.swap).register_key(&key)
        })
        .assert_success();
    }

    // The attackers swap nothing for nothing, with the nonces of the
    // pending orders of `a` and `b`. It needs no tokens and no allowance.
    let nothing = |give_token, get_token| SwapOrder {
        party: user("mallory"),
        give_token,
        get_token,
        give_amount: 0,
        min_get: 0,
    };
    let terms = nothing(contracts.token_a, contracts.token_b);
    let mallory = order(contracts, "mallory", 1, expiry, terms);
    let terms = nothing(contracts.token_b, contracts.token_a);
    let mallet = order(contracts, "mallet", 1, expiry, terms);
    swap(env, contracts, mallory, mallet).assert_success();

    // `a` and `b` both use nonce 1 too, and their swap still lands.
    let a = order(contracts, "a", 1, expiry, order_a(contracts));
    let b = order(contracts, "b", 1, expiry, order_b(contracts));
    swap(env, contracts, a, b).assert_success();
    assert_eq!(balances(env, contracts, "a"), (50, 4500));
    assert_eq!(balances(env, contracts, "b"), (950, 500));
}

/// An order fills only from the party that it names. Here `c` registers the
/// same key as `b`, as one owner of two addresses can. An order that the key
/// signed for `b` does not move the tokens of `c`.
pub fn refuses_an_order_for_another_party(
    env: &TestEnvironmentHandle,
    swap_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, swap_hash, token_hash);
    let expiry = expiry(env);
    prepare_a_and_b(env, contracts);
    let key_of_b = public_key("b");
    act(env, "c", move || {
        contracts
            .token_b
            .client()
            .adjust_allowance(&contracts.swap, 5000);
        AtomicSwapContractClient::new(&contracts.swap).register_key(&key_of_b);
    })
    .assert_success();

    let a = order(contracts, "a", 1, expiry, order_a(contracts));
    let (_, for_b) = order(contracts, "b", 1, expiry, order_b(contracts));
    let result = swap(env, contracts, a, ("c", for_b));
    assert_eq!(result.assert_abort_as::<Error>(), Error::WrongParty);
    assert_eq!(balances(env, contracts, "c"), (0, 5000));
}

use atomic_multiswap::{AtomicMultiSwapContractClient, SwapSpec};
use atomic_swap::{AtomicSwapContractClient, SwapOrder};
use ed25519_dalek::{Signer, SigningKey};
use std::panic::UnwindSafe;
use thruput_domain_separator::SignedOp as SignedOpPreimage;
use thruput_erc20_controls_if::{ERC20AdminClient, Policy};
use thruput_erc20_if::ERC20Client;
use thruput_erc20_metadata_if::{Name, Symbol};
use thruput_sdk::types::transaction::Uniquifier;
use thruput_sdk::types::{Ed25519PublicKey, Ed25519Signature};
use thruput_sdk::*;
use thruput_signed_op_if::Operation;

static MULTISWAP_NONCE: SHA256Hash = sha256_static!("MULTISWAP_NONCE");
static SWAP_NONCE: SHA256Hash = sha256_static!("SWAP_NONCE");
static TOKEN_A_NONCE: SHA256Hash = sha256_static!("TOKEN_A_NONCE");
static TOKEN_B_NONCE: SHA256Hash = sha256_static!("TOKEN_B_NONCE");

/// How many blocks an order stays valid after it is signed.
const HORIZON: i64 = 20;

fn user(name: &str) -> ContractAddress {
    ContractAddress::named(name)
}

/// Each party's signing key. In a real app, the party's wallet holds it.
fn signing_key(party: &str) -> SigningKey {
    let mut seed = [0u8; 32];
    seed[..party.len()].copy_from_slice(party.as_bytes());
    SigningKey::from_bytes(&seed)
}

fn public_key(party: &str) -> Ed25519PublicKey {
    Ed25519PublicKey::from(signing_key(party).verifying_key().to_bytes())
}

/// The multiswap contract, the swap contract, and the two tokens.
#[derive(Clone, Copy)]
struct Contracts {
    multiswap: ContractAddress,
    swap: Address<AtomicSwapContractClient>,
    token_a: Address<ERC20Client>,
    token_b: Address<ERC20Client>,
}

/// The registered contracts' code hashes.
#[derive(Clone, Copy)]
pub struct Hashes {
    pub multiswap: SHA256Hash,
    pub swap: SHA256Hash,
    pub token: SHA256Hash,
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

fn setup(env: &TestEnvironmentHandle, hashes: Hashes) -> Contracts {
    let (multiswap, swap, token_a, token_b) = act(env, "token_admin", move || {
        (
            deploy_contract(&MULTISWAP_NONCE, &hashes.multiswap),
            deploy_contract(&SWAP_NONCE, &hashes.swap),
            deploy_token(&TOKEN_A_NONCE, &hashes.token),
            deploy_token(&TOKEN_B_NONCE, &hashes.token),
        )
    })
    .assert_return_as::<(
        ContractAddress,
        ContractAddress,
        ContractAddress,
        ContractAddress,
    )>();
    Contracts {
        multiswap,
        swap: swap.into(),
        token_a: token_a.into(),
        token_b: token_b.into(),
    }
}

/// A party, the token it gives, and its balance of that token.
struct Party {
    name: &'static str,
    gives: Address<ERC20Client>,
    balance: i128,
}

/// Mints each party's balance. Then each party, in one transaction, gives
/// the swap contract an allowance of its whole balance and registers its key,
/// unless it is in `without_allowance`.
fn fund(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    parties: &[Party],
    without_allowance: &[&str],
) {
    for party in parties {
        let (owner, token, amount) = (user(party.name), party.gives, party.balance);
        act(env, "token_admin", move || {
            token.client().mint(&owner, amount)
        })
        .assert_success();
        let allowance = if without_allowance.contains(&party.name) {
            0
        } else {
            amount
        };
        let key = public_key(party.name);
        act(env, party.name, move || {
            token
                .client()
                .adjust_allowance(contracts.swap.address(), allowance);
            contracts.swap.client().register_key(&key);
        })
        .assert_success();
    }
}

fn expiry(env: &TestEnvironmentHandle) -> BlockHeight {
    let height = act(env, "reader", get_block_height).assert_return_as::<BlockHeight>();
    BlockHeight::new(*height + HORIZON)
}

/// What `party`'s wallet does off chain: sign an order for the swap
/// contract, which gives `give_amount` of one token for at least `min_get` of
/// the other.
fn spec(
    contracts: Contracts,
    party: &str,
    nonce: u64,
    expiry: BlockHeight,
    (give_token, get_token): (Address<ERC20Client>, Address<ERC20Client>),
    (give_amount, min_get): (i128, i128),
) -> SwapSpec {
    let order = SwapOrder {
        give_token,
        get_token,
        give_amount,
        min_get,
    };
    let uniquifier = Uniquifier {
        block_expiry_height: expiry,
        nonce,
    };
    let preimage = SignedOpPreimage {
        network: thruput_sdk::test_network_hash(),
        verifying_contract: *contracts.swap.address(),
        uniquifier,
        body: &order,
    }
    .preimage()
    .unwrap();
    SwapSpec {
        address: user(party),
        order: Operation {
            block_expiry_height: expiry,
            nonce,
            body: Encoded::new(&order).unwrap(),
        },
        signature: Ed25519Signature::from(signing_key(party).sign(&preimage).to_bytes()),
    }
}

/// A matcher submits the batch to the multiswap contract.
fn multi_swap(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    swaps_a: Vec<SwapSpec>,
    swaps_b: Vec<SwapSpec>,
) {
    act(env, "matcher", move || {
        AtomicMultiSwapContractClient::new(&contracts.multiswap).multi_swap(
            &contracts.swap,
            swaps_a,
            swaps_b,
        )
    })
    .assert_success();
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

/// The Soroban test's parties: three give token A, and three give token B.
fn parties(contracts: Contracts) -> [Party; 6] {
    let a = |name, balance| Party {
        name,
        gives: contracts.token_a,
        balance,
    };
    let b = |name, balance| Party {
        name,
        gives: contracts.token_b,
        balance,
    };
    [
        a("a0", 2000),
        a("a1", 3000),
        a("a2", 4000),
        b("b0", 300),
        b("b1", 295),
        b("b2", 400),
    ]
}

/// The Soroban test's orders: (give amount, least accepted) for each party.
fn orders(contracts: Contracts, expiry: BlockHeight) -> (Vec<SwapSpec>, Vec<SwapSpec>) {
    let a_for_b = (contracts.token_a, contracts.token_b);
    let b_for_a = (contracts.token_b, contracts.token_a);
    let swaps_a = vec![
        spec(contracts, "a0", 1, expiry, a_for_b, (2000, 290)),
        spec(contracts, "a1", 2, expiry, a_for_b, (3000, 350)),
        spec(contracts, "a2", 3, expiry, a_for_b, (4000, 301)),
    ];
    let swaps_b = vec![
        spec(contracts, "b0", 4, expiry, b_for_a, (300, 2100)),
        spec(contracts, "b1", 5, expiry, b_for_a, (295, 1950)),
        spec(contracts, "b2", 6, expiry, b_for_a, (400, 2900)),
    ];
    (swaps_a, swaps_b)
}

// Both test entry points call these functions with their registered contracts.

/// The Soroban `test_atomic_multi_swap`: a0 swaps with b1, and a1 with b2.
/// a2 and b0 match no one, so their orders stay unfilled and can fill in a
/// later call. Soroban's test checks that only those four parties
/// authorized a swap. Here, the balances of a2 and b0 do not change.
pub fn multi_swaps(env: &TestEnvironmentHandle, hashes: Hashes) {
    let contracts = setup(env, hashes);
    let expiry = expiry(env);
    fund(env, contracts, &parties(contracts), &[]);

    let (swaps_a, swaps_b) = orders(contracts, expiry);
    multi_swap(env, contracts, swaps_a, swaps_b);

    assert_eq!(balances(env, contracts, "a0"), (50, 290));
    assert_eq!(balances(env, contracts, "a1"), (100, 350));
    assert_eq!(balances(env, contracts, "a2"), (4000, 0));
    assert_eq!(balances(env, contracts, "b0"), (0, 300));
    assert_eq!(balances(env, contracts, "b1"), (1950, 5));
    assert_eq!(balances(env, contracts, "b2"), (2900, 50));
}

/// The Soroban `test_multi_swap_with_duplicate_account`: one party gives
/// token A in two orders, and another gives token B in two. Each order is
/// signed separately, with its own nonce.
pub fn multi_swaps_with_duplicate_account(env: &TestEnvironmentHandle, hashes: Hashes) {
    let contracts = setup(env, hashes);
    let expiry = expiry(env);
    let parties = [
        Party {
            name: "a",
            gives: contracts.token_a,
            balance: 3000,
        },
        Party {
            name: "b",
            gives: contracts.token_b,
            balance: 291,
        },
    ];
    fund(env, contracts, &parties, &[]);

    let a_for_b = (contracts.token_a, contracts.token_b);
    let b_for_a = (contracts.token_b, contracts.token_a);
    let swaps_a = vec![
        spec(contracts, "a", 1, expiry, a_for_b, (1000, 100)),
        spec(contracts, "a", 2, expiry, a_for_b, (2000, 190)),
    ];
    let swaps_b = vec![
        spec(contracts, "b", 3, expiry, b_for_a, (101, 1000)),
        spec(contracts, "b", 4, expiry, b_for_a, (190, 2000)),
    ];
    multi_swap(env, contracts, swaps_a, swaps_b);

    assert_eq!(balances(env, contracts, "a"), (0, 290));
    assert_eq!(balances(env, contracts, "b"), (3000, 1));
}

/// A matching swap that the swap contract refuses is skipped, and the rest of
/// the batch still settles. Here b1 gave no allowance, so a0 matches no one,
/// and a1 still swaps with b2. The failed swap's writes are rolled back, so
/// a0's and b1's signed orders stay unused: once b1 gives an allowance, the
/// same orders fill in a new call.
pub fn skips_a_failed_swap(env: &TestEnvironmentHandle, hashes: Hashes) {
    let contracts = setup(env, hashes);
    let expiry = expiry(env);
    fund(env, contracts, &parties(contracts), &["b1"]);

    let (swaps_a, swaps_b) = orders(contracts, expiry);
    multi_swap(env, contracts, swaps_a, swaps_b);

    assert_eq!(balances(env, contracts, "a0"), (2000, 0));
    assert_eq!(balances(env, contracts, "b1"), (0, 295));
    assert_eq!(balances(env, contracts, "a1"), (100, 350));
    assert_eq!(balances(env, contracts, "b2"), (2900, 50));

    act(env, "b1", move || {
        contracts
            .token_b
            .client()
            .adjust_allowance(contracts.swap.address(), 295)
    })
    .assert_success();
    let (mut swaps_a, mut swaps_b) = orders(contracts, expiry);
    multi_swap(
        env,
        contracts,
        vec![swaps_a.remove(0)],
        vec![swaps_b.remove(1)],
    );
    assert_eq!(balances(env, contracts, "a0"), (50, 290));
    assert_eq!(balances(env, contracts, "b1"), (1950, 5));
}

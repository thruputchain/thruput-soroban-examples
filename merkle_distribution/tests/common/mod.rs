use merkle_distribution::{Error, MerkleDistributionContractClient, Proof, Receiver};
use sha2::{Digest, Sha256};
use std::panic::UnwindSafe;
use thruput_erc20_controls_if::{ERC20AdminClient, Policy};
use thruput_erc20_if::{ERC20Client, ERC20Error};
use thruput_erc20_metadata_if::{Name, Symbol};
use thruput_sdk::*;

static DISTRIBUTION_NONCE: SHA256Hash = sha256_static!("DISTRIBUTION_NONCE");
static TOKEN_NONCE: SHA256Hash = sha256_static!("TOKEN_NONCE");

/// The tree's receivers, by index. Together they get 1000 tokens.
const AMOUNTS: [i128; 4] = [250, 300, 350, 100];

fn user(name: &str) -> ContractAddress {
    ContractAddress::named(name)
}

fn receiver(index: u32) -> Receiver {
    Receiver {
        index,
        address: user(&format!("receiver{index}")),
        amount: AMOUNTS[index as usize],
    }
}

fn sha256(bytes: &[u8]) -> SHA256Hash {
    SHA256Hash::from(<[u8; 32]>::from(Sha256::digest(bytes)))
}

/// A leaf's hash: the SHA-256 of the receiver's encoding.
fn leaf(receiver: &Receiver) -> SHA256Hash {
    sha256(&encode_xdr(receiver).unwrap())
}

/// A node's hash: the SHA-256 of its two children, smaller first.
fn node(a: SHA256Hash, b: SHA256Hash) -> SHA256Hash {
    let (left, right) = if a < b { (a, b) } else { (b, a) };
    sha256(&[left.as_ref(), right.as_ref()].concat())
}

/// The Merkle tree of the four receivers, built off chain: its root, and the
/// proof for each index.
fn tree() -> (SHA256Hash, [Proof; 4]) {
    let leaves: Vec<SHA256Hash> = (0..4).map(|index| leaf(&receiver(index))).collect();
    let pairs = [node(leaves[0], leaves[1]), node(leaves[2], leaves[3])];
    let root = node(pairs[0], pairs[1]);
    let proofs = [0, 1, 2, 3].map(|index: usize| {
        let sibling_leaf = leaves[index ^ 1];
        let sibling_pair = pairs[(index / 2) ^ 1];
        Proof::try_from(vec![sibling_leaf, sibling_pair]).unwrap()
    });
    (root, proofs)
}

/// The distribution contract and its token.
#[derive(Clone, Copy)]
struct Contracts {
    distribution: ContractAddress,
    token: ContractAddress,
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

/// Like the Soroban test: the funder has a token, and funds the distribution
/// with 1000 tokens. In one transaction, the funder deploys the contract,
/// gives it an allowance, and initializes it, which pulls the tokens.
fn setup(
    env: &TestEnvironmentHandle,
    distribution_hash: SHA256Hash,
    token_hash: SHA256Hash,
) -> Contracts {
    let (root, _) = tree();
    let (distribution, token) = act(env, "funder", move || {
        let token = deploy_contract(&TOKEN_NONCE, &token_hash);
        ERC20AdminClient::new(&token).initialize(
            &user("funder"),
            Name::try_from("name").unwrap(),
            Symbol::try_from("symbol").unwrap(),
            7,
            Policy {
                auth_required: false,
                auth_revocable: false,
                clawback_enabled: false,
            },
        );
        ERC20Client::new(&token).mint(&user("funder"), 1000);

        let distribution = deploy_contract(&DISTRIBUTION_NONCE, &distribution_hash);
        ERC20Client::new(&token).adjust_allowance(&distribution, 1000);
        MerkleDistributionContractClient::new(&distribution).initialize(
            root,
            Address::from_ref(&token),
            1000,
        );
        (distribution, token)
    })
    .assert_return_as::<(ContractAddress, ContractAddress)>();
    Contracts {
        distribution,
        token,
    }
}

/// `caller` submits a claim for `index` with `amount`, in the current block.
fn submit_claim(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    caller: &str,
    index: u32,
    amount: i128,
) -> TransactResult {
    let (_, proofs) = tree();
    let (receiver, proof) = (receiver(index).address, proofs[index as usize].clone());
    submit(env, caller, move || {
        MerkleDistributionContractClient::new(&contracts.distribution)
            .claim(index, &receiver, amount, proof)
    })
}

fn claim(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    caller: &str,
    index: u32,
    amount: i128,
) -> TransactResult {
    let result = submit_claim(env, contracts, caller, index, amount);
    env.advance_block();
    result
}

fn balance(env: &TestEnvironmentHandle, contracts: Contracts, owner: ContractAddress) -> i128 {
    act(env, "reader", move || {
        ERC20Client::new(&contracts.token).get_balance_of(&owner)
    })
    .assert_return_as()
}

// Both test entry points call these functions with their registered contracts.

/// The Soroban `test_valid_claim`: a valid proof sends the amount to the
/// receiver. Soroban's test checks that the claim needs no authorization.
/// Here a relayer, not the receiver, submits it.
pub fn valid_claim(
    env: &TestEnvironmentHandle,
    distribution_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, distribution_hash, token_hash);

    claim(env, contracts, "relayer", 3, 100).assert_success();
    assert_eq!(balance(env, contracts, receiver(3).address), 100);
    assert_eq!(balance(env, contracts, contracts.distribution), 900);
}

/// The Soroban `test_double_claim`: a second claim of an index throws
/// `Error::AlreadyClaimed`.
pub fn double_claim(
    env: &TestEnvironmentHandle,
    distribution_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, distribution_hash, token_hash);

    claim(env, contracts, "relayer", 3, 100).assert_success();
    let result = claim(env, contracts, "relayer", 3, 100);
    assert_eq!(result.assert_abort_as::<Error>(), Error::AlreadyClaimed);
    assert_eq!(balance(env, contracts, receiver(3).address), 100);
}

/// The Soroban `test_bad_claim`: a claim with another amount does not match
/// the tree, and throws `Error::InvalidProof`.
pub fn bad_claim(
    env: &TestEnvironmentHandle,
    distribution_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, distribution_hash, token_hash);

    let result = claim(env, contracts, "relayer", 3, 100_000);
    assert_eq!(result.assert_abort_as::<Error>(), Error::InvalidProof);
    assert_eq!(balance(env, contracts, contracts.distribution), 1000);
}

/// Initialization pulls the funding through the funder's allowance. Without
/// one, the token refuses it.
pub fn funding_needs_an_allowance(
    env: &TestEnvironmentHandle,
    distribution_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, distribution_hash, token_hash);
    let (root, _) = tree();

    // A second distribution, initialized without an allowance.
    static OTHER_NONCE: SHA256Hash = sha256_static!("OTHER_DISTRIBUTION_NONCE");
    let result = act(env, "funder", move || {
        let other = deploy_contract(&OTHER_NONCE, &distribution_hash);
        MerkleDistributionContractClient::new(&other).initialize(
            root,
            Address::from_ref(&contracts.token),
            1000,
        );
    });
    assert_eq!(result.assert_abort_as::<ERC20Error>(), ERC20Error::TooLarge);
}

/// Two claims of one index in one block both see it unclaimed, and the
/// contract holds enough tokens for both. The exclusive write lets only one
/// land. Claims of different indexes in one block both land, because each
/// index has its own entry.
pub fn same_block_claims(
    env: &TestEnvironmentHandle,
    distribution_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, distribution_hash, token_hash);

    submit_claim(env, contracts, "relayer1", 2, 350).assert_success();
    submit_claim(env, contracts, "relayer2", 2, 350).assert_commit_failed_nondeterministically();
    env.advance_block();
    assert_eq!(balance(env, contracts, receiver(2).address), 350);
    assert_eq!(balance(env, contracts, contracts.distribution), 650);

    submit_claim(env, contracts, "relayer1", 0, 250).assert_success();
    submit_claim(env, contracts, "relayer2", 1, 300).assert_success();
    env.advance_block();
    assert_eq!(balance(env, contracts, contracts.distribution), 100);
}

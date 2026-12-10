//! Distributes tokens to receivers that are fixed in advance, such as an
//! airdrop, rewards, or vesting. The contract stores only the root of a
//! Merkle tree of the receivers. A claim proves that its receiver is a leaf
//! of the tree. Proofs are made off chain.

use thruput_erc20_if::ERC20Client;
use thruput_sdk::crypto::sha256;
use thruput_sdk::storage::{Map, Value};
use thruput_sdk::*;

/// The sibling hashes from a leaf to the root. 32 levels allow 2^32 leaves.
pub type Proof = VecM<SHA256Hash, 32>;

#[contract_exception]
pub enum Error {
    AlreadyClaimed = 1,
    InvalidProof = 2,
    AlreadyInitialized = 3,
}

/// A leaf of the tree: a receiver and its amount. A leaf's hash is the
/// SHA-256 of its encoding. The type is exported in the contract spec, so
/// off-chain tools can encode it and build the tree.
#[contract_type(export)]
#[derive(Clone)]
#[cfg_attr(not(target_arch = "riscv32"), derive(Debug))]
pub struct Receiver {
    pub index: u32,
    pub address: ContractAddress,
    pub amount: i128,
}

#[contract_type]
#[cfg_attr(not(target_arch = "riscv32"), derive(Debug))]
pub struct Config {
    pub root_hash: SHA256Hash,
    pub token: Address<ERC20Client>,
}

#[thruput_sdk::storage]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct MerkleDistributionContract {
    config: Value<Config>,
    /// One entry for each claimed index, so claims of different indexes do
    /// not conflict.
    claimed: Map<u32, Value<bool>>,
}

/// The root that `proof` gives for `leaf`. Each step hashes the two child
/// hashes, smaller first, so a proof needs no left or right flags.
fn root_from_proof(leaf: &Receiver, proof: &Proof) -> SHA256Hash {
    // Encoding a fixed-size type cannot fail. Soroban's `to_xdr` panics too.
    let mut hash = sha256(&encode_xdr(leaf).unwrap());
    for sibling in proof.iter() {
        let (left, right) = if hash < *sibling {
            (hash, *sibling)
        } else {
            (*sibling, hash)
        };
        let mut combined = [0u8; 64];
        combined[..32].copy_from_slice(left.as_ref());
        combined[32..].copy_from_slice(right.as_ref());
        hash = sha256(&combined);
    }
    hash
}

#[contract(throws = Error)]
impl MerkleDistributionContract {
    /// Stores the tree's root and the token, and moves `funding_amount` of
    /// the token from the caller to this contract. The caller must first
    /// give this contract an allowance of `funding_amount`. Deploy, approve,
    /// and initialize in one transaction.
    pub fn initialize(
        &mut self,
        root_hash: SHA256Hash,
        token: &Address<ERC20Client>,
        funding_amount: i128,
    ) {
        ensure(
            self.config.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );
        self.config.set_exclusive(&Config {
            root_hash,
            token: *token,
        });
        token
            .client()
            .transfer_from(&get_caller(), &get_current_address(), funding_amount);
    }

    /// Sends `amount` to `receiver` if the receiver, at `index`, is a leaf of
    /// the tree and the index is not claimed yet. Anyone can submit the
    /// claim: the tokens go to the receiver in the leaf.
    pub fn claim(&mut self, index: u32, receiver: &ContractAddress, amount: i128, proof: Proof) {
        ensure(
            self.claimed
                .at(&index)
                .try_get()
                .none_if_missing()
                .is_none(),
            Error::AlreadyClaimed,
        );

        let leaf = Receiver {
            index,
            address: *receiver,
            amount,
        };
        let config = self.config.get();
        ensure(
            root_from_proof(&leaf, &proof) == config.root_hash,
            Error::InvalidProof,
        );

        config.token.client().transfer(receiver, amount);

        // Claims in one block read the same snapshot. The exclusive write
        // lets only one claim of this index land.
        self.claimed.at_mut(&index).set_exclusive(&true);
    }
}

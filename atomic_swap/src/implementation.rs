//! An atomic token swap between two parties. Each party signs an order for
//! only its own side, off chain, so the parties do not need to know each
//! other. Anyone who finds two matching orders can submit the swap.

use thruput_erc20_if::ERC20Client;
use thruput_sdk::storage::{Map, Node, Value};
use thruput_sdk::types::transaction::Uniquifier;
use thruput_sdk::types::{Ed25519PublicKey, Ed25519Signature};
use thruput_sdk::*;
use thruput_signed_op::{Operation, SignedOpError, SignedOpReplayCache};

#[contract_exception]
pub enum Error {
    NotEnoughTokenB = 1,
    NotEnoughTokenA = 2,
    KeyNotRegistered = 3,
    TokensDoNotMatch = 4,
    WrongParty = 5,
}

/// What a party signs: its own side of a swap. Orders are symmetric, so an
/// order can fill either side.
#[contract_type]
#[derive(Clone, Copy)]
#[cfg_attr(not(target_arch = "riscv32"), derive(Debug))]
pub struct SwapOrder {
    /// The party whose tokens the order moves. A key that signs for two
    /// addresses cannot have an order for one address fill from the other.
    pub party: ContractAddress,
    /// The token the party gives.
    pub give_token: Address<ERC20Client>,
    /// The token the party gets.
    pub get_token: Address<ERC20Client>,
    /// The most the party gives.
    pub give_amount: i128,
    /// The least the party accepts.
    pub min_get: i128,
}

#[thruput_sdk::storage]
pub struct AtomicSwapContract {
    /// The key each party signs orders with.
    keys: Map<ContractAddress, Value<Ed25519PublicKey>>,
    /// The orders already used, for each party, so each order fills once.
    /// Each party has its own nonces: one shared cache would let any
    /// address use up another party's nonce and so cancel its order.
    replay: Map<ContractAddress, Node<SignedOpReplayCache>>,
}

impl AtomicSwapContract {
    /// Checks `party`'s signed order against the key the party registered,
    /// marks it used, and returns it. The order must name `party`.
    fn accept(
        &mut self,
        party: &ContractAddress,
        order: &Operation<SwapOrder>,
        signature: &Ed25519Signature,
    ) -> SwapOrder {
        let key = self
            .keys
            .at(party)
            .try_get()
            .none_if_missing()
            .or_throw(Error::KeyNotRegistered);
        let order = self.replay.at_mut(party).consume(order, signature, &key);
        ensure(order.party == *party, Error::WrongParty);
        order
    }
}

#[contract(throws(Error, SignedOpError))]
impl AtomicSwapContract {
    /// Sets the key that signs the caller's orders. A party calls it once,
    /// with an allowance for this contract on the token it gives.
    pub fn register_key(&mut self, key: &Ed25519PublicKey) {
        self.keys.at_mut(&get_caller()).set(key);
    }

    /// Swaps `a`'s order with `b`'s, atomically. Each party gets the least
    /// that it accepts, which is an arbitrary choice: both could get the
    /// other's full amount instead.
    pub fn swap(
        &mut self,
        a: &ContractAddress,
        order_a: Operation<SwapOrder>,
        signature_a: &Ed25519Signature,
        b: &ContractAddress,
        order_b: Operation<SwapOrder>,
        signature_b: &Ed25519Signature,
    ) {
        let order_a = self.accept(a, &order_a, signature_a);
        let order_b = self.accept(b, &order_b, signature_b);

        ensure(
            order_a.give_token == order_b.get_token && order_a.get_token == order_b.give_token,
            Error::TokensDoNotMatch,
        );
        ensure(
            order_b.give_amount >= order_a.min_get,
            Error::NotEnoughTokenB,
        );
        ensure(
            order_a.give_amount >= order_b.min_get,
            Error::NotEnoughTokenA,
        );

        // Each token goes straight from one party to the other, through the
        // allowance that each party gave this contract.
        order_a
            .give_token
            .client()
            .transfer_from(a, b, order_b.min_get);
        order_b
            .give_token
            .client()
            .transfer_from(b, a, order_a.min_get);
    }

    /// Deletes the record of `party`'s used order once its expiry block has
    /// passed, which frees its storage. Anyone can call it. Before the
    /// expiry, it throws `SignedOpError::NotYetExpired`.
    pub fn prune(&mut self, party: &ContractAddress, block_expiry_height: BlockHeight, nonce: u64) {
        self.replay.at_mut(party).prune(&Uniquifier {
            block_expiry_height,
            nonce,
        });
    }
}

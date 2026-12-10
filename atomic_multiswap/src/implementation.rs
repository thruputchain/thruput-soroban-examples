//! Matches a batch of swap orders between parties that give token A and
//! parties that give token B, by a simple price check. Each match is a swap
//! through the atomic swap contract.
//!
//! The parties do not need to know each other, or that this contract uses
//! their orders: each order is signed for the swap contract, which verifies
//! it. This contract only matches orders and submits them.

use alloc::vec::Vec;
use atomic_swap::{AtomicSwapContractClient, SwapOrder};
use thruput_sdk::types::Ed25519Signature;
use thruput_sdk::*;
use thruput_signed_op_if::Operation;

/// A party's signed order.
#[contract_type]
pub struct SwapSpec {
    pub address: ContractAddress,
    pub order: Operation<SwapOrder>,
    pub signature: Ed25519Signature,
}

pub struct AtomicMultiSwapContract;

impl SwapSpec {
    /// The order's fields. A body that does not decode cannot match.
    fn terms(&self) -> Option<SwapOrder> {
        self.order.body.decode().ok()
    }

    /// A copy of the signed order, for one swap attempt. `Operation` does not
    /// implement `Clone`.
    fn order(&self) -> Operation<SwapOrder> {
        Operation {
            block_expiry_height: self.order.block_expiry_height,
            nonce: self.order.nonce,
            body: self.order.body.clone(),
        }
    }
}

#[contract]
impl AtomicMultiSwapContract {
    /// Swaps each order in `swaps_a` with the first order in `swaps_b` that
    /// matches its price and that the swap contract accepts. An order that
    /// matches nothing stays unfilled, and can fill in a later call.
    pub fn multi_swap(
        swap_contract: &Address<AtomicSwapContractClient>,
        swaps_a: Vec<SwapSpec>,
        swaps_b: Vec<SwapSpec>,
    ) {
        let swap = swap_contract.client();
        let mut swaps_b = swaps_b;
        for acc_a in swaps_a {
            let Some(order_a) = acc_a.terms() else {
                continue;
            };
            for i in 0..swaps_b.len() {
                let Some(order_b) = swaps_b[i].terms() else {
                    continue;
                };
                if order_a.give_amount >= order_b.min_get && order_a.min_get <= order_b.give_amount
                {
                    // A batch does not need every swap to succeed, so a
                    // failed swap is skipped. Its writes are rolled back, so
                    // its orders stay unused.
                    let acc_b = &swaps_b[i];
                    if swap
                        .try_swap(
                            &acc_a.address,
                            acc_a.order(),
                            &acc_a.signature,
                            &acc_b.address,
                            acc_b.order(),
                            &acc_b.signature,
                        )
                        .is_ok()
                    {
                        swaps_b.remove(i);
                        break;
                    }
                }
            }
        }
    }
}

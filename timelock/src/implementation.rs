//! A timelock: a simplified claimable balance, like Stellar's. A depositor
//! puts an amount of a token in the contract. One of up to 10 claimants can
//! then claim it, before or after a timepoint.

use alloc::vec::Vec;
use thruput_erc20_if::ERC20Client;
use thruput_sdk::block::get_block_timepoint;
use thruput_sdk::storage::{Deletable, Value};
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    TooManyClaimants = 1,
    AlreadyInitialized = 2,
    NotClaimant = 3,
    TimePredicateNotFulfilled = 4,
    NothingToClaim = 5,
}

#[contract_type]
#[derive(Clone, Copy)]
#[cfg_attr(feature = "dev", derive(Debug))]
pub enum TimeBoundKind {
    Before = 0,
    After = 1,
}

#[contract_type]
#[derive(Clone, Copy)]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct TimeBound {
    pub kind: TimeBoundKind,
    pub timepoint: TimePoint,
}

#[contract_type]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct ClaimableBalance {
    pub token: ContractAddress,
    pub amount: i128,
    pub claimants: Vec<ContractAddress>,
    pub time_bound: TimeBound,
}

#[thruput_sdk::storage]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct ClaimableBalanceContract {
    /// Set by the deposit and never cleared, so the contract takes one
    /// deposit only.
    initialized: Value<bool>,
    /// Deleted by the claim.
    balance: Value<ClaimableBalance>,
}

/// The 'timelock' part: check the block's timepoint against the bound. Both
/// bounds include the timepoint itself.
fn check_time_bound(time_bound: &TimeBound) -> bool {
    let now = get_block_timepoint();
    match time_bound.kind {
        TimeBoundKind::Before => now <= time_bound.timepoint,
        TimeBoundKind::After => now >= time_bound.timepoint,
    }
}

#[contract(throws = Error)]
impl ClaimableBalanceContract {
    /// Moves `amount` of `token` from the caller to this contract, for one of
    /// `claimants` to claim. The caller must first give this contract an
    /// allowance of `amount`, in the same transaction.
    pub fn deposit(
        &mut self,
        token: &ContractAddress,
        amount: i128,
        claimants: Vec<ContractAddress>,
        time_bound: TimeBound,
    ) {
        ensure(claimants.len() <= 10, Error::TooManyClaimants);
        ensure(
            self.initialized.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );

        // The caller is the depositor. The contract can spend only the
        // allowance that the caller gave it.
        ERC20Client::new(token).transfer_from(&get_caller(), &get_current_address(), amount);

        // The exclusive writes let only one deposit land in a block.
        self.balance.set_exclusive(&ClaimableBalance {
            token: *token,
            amount,
            claimants,
            time_bound,
        });
        self.initialized.set_exclusive(&true);
    }

    /// Sends the deposit to the caller, if the caller is a claimant and the
    /// time bound holds.
    pub fn claim(&mut self) {
        let claimant = get_caller();
        let balance = self
            .balance
            .try_get()
            .none_if_missing()
            .unwrap_or_else(|| throw(Error::NothingToClaim));

        ensure(
            check_time_bound(&balance.time_bound),
            Error::TimePredicateNotFulfilled,
        );
        ensure(balance.claimants.contains(&claimant), Error::NotClaimant);

        ERC20Client::new(&balance.token).transfer(&claimant, balance.amount);

        // Claims in one block read the same snapshot, so each sees the
        // deposit. The exclusive delete lets only one of them land, even when
        // the contract holds enough tokens for more than one.
        self.balance.delete_exclusive();
    }
}

//! The [timelock](../../timelock/README.md) contract, changed a little to
//! show fuzzing. A depositor puts an amount of a token in the contract, and
//! the claimants can claim parts of it, before or after a timepoint.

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
    DepositNotPositive = 6,
    NoClaimants = 7,
    ClaimTooLarge = 8,
    ClaimNotPositive = 9,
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
    /// What is left to claim. Deleted when nothing is left.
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
    /// Moves `amount` of `token` from the caller to this contract, for
    /// `claimants` to claim. The caller must first give this contract an
    /// allowance of `amount`, in the same transaction.
    pub fn deposit(
        &mut self,
        token: &ContractAddress,
        amount: i128,
        claimants: Vec<ContractAddress>,
        time_bound: TimeBound,
    ) {
        ensure(amount > 0, Error::DepositNotPositive);
        ensure(!claimants.is_empty(), Error::NoClaimants);
        ensure(claimants.len() <= 10, Error::TooManyClaimants);
        ensure(
            self.initialized.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );

        // The caller is the depositor. The contract can spend only the
        // allowance that the caller gave it.
        ERC20Client::new(token).transfer_from(&get_caller(), &get_current_address(), amount);

        // The exclusive writes let only one deposit land in a block. Plain
        // writes would let two identical deposits land, because writes of
        // the same value to a key do not conflict.
        self.balance.set_exclusive(&ClaimableBalance {
            token: *token,
            amount,
            claimants,
            time_bound,
        });
        self.initialized.set_exclusive(&true);
    }

    /// Sends `amount` of the deposit to the caller, if the caller is a
    /// claimant, the time bound holds, and the amount is more than 0 and at
    /// most what is left.
    pub fn claim(&mut self, amount: i128) {
        let claimant = get_caller();
        let mut balance = self
            .balance
            .try_get()
            .none_if_missing()
            .or_throw(Error::NothingToClaim);

        ensure(
            check_time_bound(&balance.time_bound),
            Error::TimePredicateNotFulfilled,
        );
        ensure(balance.claimants.contains(&claimant), Error::NotClaimant);
        ensure(amount > 0, Error::ClaimNotPositive);
        ensure(amount <= balance.amount, Error::ClaimTooLarge);

        ERC20Client::new(&balance.token).transfer(&claimant, amount);

        // Claims in one block read the same snapshot, so each sees the same
        // balance. The exclusive write or delete lets only one of them land.
        // Plain writes would let two equal claims land, because both write
        // the same remaining balance.
        balance.amount -= amount;
        if balance.amount > 0 {
            self.balance.set_exclusive(&balance);
        } else {
            self.balance.delete_exclusive();
        }
    }

    /// Whether a deposit was made. The tests read it to check the
    /// contract's state.
    #[contract(effect = "readOnly")]
    pub fn initialized(&self) -> bool {
        self.initialized.try_get().none_if_missing().is_some()
    }

    /// What is left to claim, if anything. The tests read it to check the
    /// contract's state.
    #[contract(effect = "readOnly")]
    pub fn claimable_balance(&self) -> Option<ClaimableBalance> {
        self.balance.try_get().none_if_missing()
    }
}

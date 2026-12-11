//! A multisig account with a spend policy for each token. Any one signer can
//! act for the account, but spending more than a token's limit needs every
//! signer.
//!
//! The node authenticates the signers when it admits a transaction. The
//! policy is ordinary code in the methods that act for the account.

use alloc::vec::Vec;
use thruput_erc20_controls_if::ERC20BurnClient;
use thruput_erc20_if::ERC20Client;
use thruput_sdk::storage::{Map, Value};
use thruput_sdk::sys::{SyscallErrorCode, SyscallNo};
use thruput_sdk::*;

/// The number of key slots that an address has.
pub const MAX_SIGNERS: usize = 21;

#[contract_exception]
pub enum Error {
    NotEnoughSigners = 1,
    AlreadyInitialized = 2,
    InvalidSigners = 3,
    NotRootInvocation = 4,
}

#[thruput_sdk::storage]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct AccountContract {
    /// The number of signers. Each has weight 1.
    signers: Value<u32>,
    /// The most of each token that fewer than all signers can spend in one
    /// call.
    limits: Map<ContractAddress, Value<i128>>,
}

impl AccountContract {
    /// The weight that this transaction claimed. The node admitted the
    /// transaction only if the signatures reach this weight, so at least
    /// this many signers signed.
    ///
    /// Only the root invocation carries the account's own signatures. A call
    /// from another contract is refused.
    fn signed_weight() -> u32 {
        let mut sender = ContractAddress::default();
        match sys::raw_GetMsgSender(&mut sender) {
            Err(e) if e == SyscallErrorCode::kSyscallErrorCodeIsRootTransaction.into() => {}
            _ => throw(Error::NotRootInvocation),
        }
        match get_auth_claim() {
            Ok(AuthClaim::kSourceAddressAuthData {
                source_address_claim,
            }) => source_address_claim.required_weight,
            _ => throw(Error::NotRootInvocation),
        }
    }

    fn all_signed(&self) -> bool {
        Self::signed_weight() >= self.signers.get()
    }

    /// The policy: every signer can spend any amount. Fewer signers can
    /// spend at most the token's limit, if it has one.
    fn authorize_spend(&self, token: &ContractAddress, amount: i128) {
        if self.all_signed() {
            return;
        }
        if let Some(limit) = self.limits.at(token).try_get().none_if_missing() {
            ensure(amount <= limit, Error::NotEnoughSigners);
        }
    }
}

#[contract(throws = Error)]
impl AccountContract {
    /// Registers `signers` as the account's keys: 1 to 21 different Ed25519
    /// or ML-DSA-65 keys. Each has weight 1, and one signature is enough to
    /// submit a transaction. Deploy and initialize in one transaction.
    pub fn initialize(&mut self, signers: Vec<PublicKey>) {
        ensure(
            self.signers.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );
        ensure(
            !signers.is_empty() && signers.len() <= MAX_SIGNERS,
            Error::InvalidSigners,
        );
        // A key in two slots would count as two signers, so its holder
        // alone could pass for more than one.
        let distinct = (1..signers.len()).all(|i| !signers[..i].contains(&signers[i]));
        ensure(distinct, Error::InvalidSigners);
        self.signers.set_exclusive(&(signers.len() as u32));

        for (slot, signer) in (0..).zip(signers) {
            add_address_public_key(slot, signer, 1)
                .or_syscall_throw(SyscallNo::kChangePublicKeyRegistration);
        }
        set_address_required_weight(1).or_syscall_throw(SyscallNo::kWriteAddressRequiredWeight);
    }

    /// Adds a limit on spending `token` without every signer. Changing the
    /// account needs every signer.
    pub fn add_limit(&mut self, token: &ContractAddress, limit: i128) {
        ensure(self.all_signed(), Error::NotEnoughSigners);
        self.limits.at_mut(token).set_exclusive(&limit);
    }

    /// Transfers `amount` of `token` from the account to `to`.
    pub fn transfer(&self, token: &Address<ERC20Client>, to: &ContractAddress, amount: i128) {
        self.authorize_spend(token.address(), amount);
        token.client().transfer(to, amount);
    }

    /// Changes `spender`'s allowance of the account's `token` by
    /// `difference`. An increase counts as spending.
    pub fn adjust_allowance(
        &self,
        token: &Address<ERC20Client>,
        spender: &ContractAddress,
        difference: i128,
    ) {
        self.authorize_spend(token.address(), difference);
        token.client().adjust_allowance(spender, difference);
    }

    /// Burns `amount` of the account's `token`.
    pub fn burn(&self, token: &Address<ERC20BurnClient>, amount: i128) {
        self.authorize_spend(token.address(), amount);
        token.client().burn(amount);
    }
}

//! An account that any one of its keys can authorize. The contract registers
//! the keys on its own address. Each key has weight 1, and the address
//! requires a weight of 1, so the node admits a transaction from this address
//! when one registered key signs it.

use alloc::vec::Vec;
use thruput_sdk::call::{CallOutcome, ReturnBuf, contract_call};
use thruput_sdk::storage::Value;
use thruput_sdk::sys::{SyscallErrorCode, SyscallNo};
use thruput_sdk::*;

/// The number of key slots that an address has.
pub const MAX_SIGNERS: usize = 21;

#[contract_exception]
pub enum Error {
    AlreadyInitialized = 1,
    InvalidSigners = 2,
    NotRootInvocation = 3,
    CallFaulted = 4,
}

#[thruput_sdk::storage]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct Account {
    initialized: Value<bool>,
}

#[contract(throws = Error)]
impl Account {
    /// Registers `signers` as the account's keys: 1 to 21 Ed25519 or
    /// ML-DSA-65 keys. Deploy and initialize in one transaction, so that no
    /// one else can register their keys first.
    pub fn initialize(&mut self, signers: Vec<PublicKey>) {
        ensure(
            self.initialized.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );
        ensure(
            !signers.is_empty() && signers.len() <= MAX_SIGNERS,
            Error::InvalidSigners,
        );
        self.initialized.set_exclusive(&true);

        // Each key has weight 1, and the address requires a weight of 1, so
        // one signature is enough. The node enforces this at admission.
        for (slot, signer) in (0..).zip(signers) {
            add_address_public_key(slot, signer, 1)
                .or_syscall_throw(SyscallNo::kChangePublicKeyRegistration);
        }
        set_address_required_weight(1).or_syscall_throw(SyscallNo::kWriteAddressRequiredWeight);
    }

    /// Calls `entrypoint` on `target` with `calldata`, as this account, and
    /// returns the result's bytes. Only a transaction from this account can
    /// call it: this frame must be the root invocation, which the node
    /// admits only with a signature from a registered key.
    pub fn invoke(
        &self,
        target: &ContractAddress,
        entrypoint: ContractEntrypointID,
        gas_limit: u64,
        calldata: &[u8],
    ) -> BytesM {
        // The root invocation has no caller. Any other caller is a contract
        // that calls this method, which no key authorized.
        let mut sender = ContractAddress::default();
        match sys::raw_GetMsgSender(&mut sender) {
            Err(e) if e == SyscallErrorCode::kSyscallErrorCodeIsRootTransaction.into() => {}
            _ => throw(Error::NotRootInvocation),
        }

        let mut return_buf = ReturnBuf::new();
        match contract_call(
            target,
            entrypoint,
            gas_limit,
            calldata,
            &AuthHandleBuf::new(),
            InvokeFlagSet::default(),
            &mut return_buf,
            &mut AuthHandleBuf::new(),
        ) {
            Ok(CallOutcome::Return) => BytesM(return_buf.as_slice().to_vec()),
            // Pass the target's own error on.
            Ok(CallOutcome::Abort) => contract_abort(return_buf.as_slice()),
            Err(_) => throw(Error::CallFaulted),
        }
    }
}

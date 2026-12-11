//! An account that verifies no signature of its own. It delegates
//! authentication to other addresses: its registered signers. A signer is
//! any address, such as a key's account or another account contract, and
//! authenticates itself in its own way. The account acts when a signer calls
//! it.

use alloc::vec::Vec;
use thruput_sdk::call::{CallOutcome, ReturnBuf, contract_call};
use thruput_sdk::storage::{Map, Value};
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    UnknownDelegate = 1,
    InsufficientDelegates = 2,
    AlreadyInitialized = 3,
    CallFaulted = 4,
}

#[thruput_sdk::storage]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct ModularAccount {
    initialized: Value<bool>,
    /// The addresses that can act for this account.
    signers: Map<ContractAddress, Value<bool>>,
}

#[contract(throws = Error)]
impl ModularAccount {
    /// Registers the addresses that can act for this account. With no
    /// signer, no one could ever use the account, so an empty list is
    /// refused. Deploy and initialize in one transaction.
    pub fn initialize(&mut self, signers: Vec<ContractAddress>) {
        ensure(
            self.initialized.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );
        ensure(!signers.is_empty(), Error::InsufficientDelegates);
        self.initialized.set_exclusive(&true);
        for signer in signers {
            self.signers.at_mut(&signer).set_exclusive(&true);
        }
    }

    /// Calls `entrypoint` on `target` with `calldata`, as this account, and
    /// returns the result's bytes. The caller must be a registered signer.
    /// A real account might require more than one signer.
    pub fn invoke(
        &self,
        target: &ContractAddress,
        entrypoint: ContractEntrypointID,
        gas_limit: u64,
        calldata: &[u8],
    ) -> BytesM {
        // The caller authenticated itself before it reached this frame: the
        // node admitted its transaction, or its own contract code ran.
        ensure(
            self.signers
                .at(&get_caller())
                .try_get()
                .none_if_missing()
                .is_some(),
            Error::UnknownDelegate,
        );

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

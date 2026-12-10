use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    NotAuthorized = 1,
}

/// The payload of an auth token that lets this contract run
/// `authorized_fn_c` for the token's minter.
#[contract_type]
#[derive(Clone, Copy)]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct AuthorizeFnC {}

pub struct ContractC;

#[contract(throws = Error)]
impl ContractC {
    /// Requires `authorizer`'s authorization: an auth token that
    /// `authorizer` minted for this contract. The caller does not matter, so
    /// the token can come through other contracts.
    pub fn authorized_fn_c(authorizer: &ContractAddress, auth: Signed<AuthorizeFnC>) {
        // `consume` fails unless this contract is the token's consumer. It
        // returns the minter, which the runtime set and no one can choose.
        let (AuthorizeFnC {}, minter) = auth.consume();
        ensure(minter == *authorizer, Error::NotAuthorized);
    }
}

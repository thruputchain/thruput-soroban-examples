use contract_c::{AuthorizeFnC, ContractCClient};
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    NotAuthorized = 1,
}

pub struct ContractB;

#[contract(throws = Error)]
impl ContractB {
    /// Requires `authorizer`'s authorization, then calls contract C for it.
    /// `auth` is the authorizer's token for contract C, which this contract
    /// passes on but cannot use.
    pub fn authorized_fn_b(
        authorizer: &ContractAddress,
        contract_c: &Address<ContractCClient>,
        auth: Signed<AuthorizeFnC>,
    ) {
        // The authorizer called this contract directly, so the caller check
        // is enough here.
        ensure(get_caller() == *authorizer, Error::NotAuthorized);
        contract_c.client().authorized_fn_c(authorizer, auth);
    }
}

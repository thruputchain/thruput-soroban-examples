use contract_b::ContractBClient;
use contract_c::{AuthorizeFnC, ContractCClient};
use thruput_sdk::mintable::MintableType;
use thruput_sdk::*;

/// The value that a token minter writes for an `AuthorizeFnC` payload.
type AuthorizeFnCPreimage = <AuthorizeFnC as MintableType>::Preimage;

pub struct ContractA;

#[contract]
impl ContractA {
    /// Calls contract B, which calls contract C. Both require this contract's
    /// authorization. B sees this contract as its caller. C sees B as its
    /// caller, so this contract gives C an auth token, which B passes on.
    pub fn call_b(contract_b: &Address<ContractBClient>, contract_c: &Address<ContractCClient>) {
        // A token that only contract C can consume, valid through this block.
        // The runtime records this contract as its minter.
        let auth = mint_auth_token(
            get_block_height(),
            AuthTokenPreimage {
                consumer: *contract_c.address(),
                data: AuthorizeFnCPreimage {},
            },
        );
        contract_b
            .client()
            .authorized_fn_b(&get_current_address(), contract_c, auth);
    }
}

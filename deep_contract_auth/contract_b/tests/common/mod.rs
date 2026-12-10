use contract_b::{ContractBClient, Error};
use contract_c::{AuthorizeFnC, ContractCClient};
use thruput_sdk::mintable::MintableType;
use thruput_sdk::*;

static B_NONCE: DeployNonce = DeployNonce::new(sha256_static!("CONTRACT_B_NONCE"));
static C_NONCE: DeployNonce = DeployNonce::new(sha256_static!("CONTRACT_C_NONCE"));

type AuthorizeFnCPreimage = <AuthorizeFnC as MintableType>::Preimage;

fn user(name: &str) -> ContractAddress {
    ContractAddress::named(name)
}

/// `caller` deploys both contracts, mints a token for contract C, and calls
/// contract B for `authorizer` with it, in one transaction. The caller is the
/// token's minter.
fn call_b(
    env: &TestEnvironmentHandle,
    b_hash: ContractHash<ContractBClient>,
    c_hash: ContractHash<ContractCClient>,
    caller: &str,
    authorizer: &str,
) -> TransactResult {
    let authorizer = user(authorizer);
    env.transact(|tx| {
        tx.call(&user(caller)).run(move || {
            let contract_b = b_hash.deploy(&B_NONCE);
            let contract_c = c_hash.deploy(&C_NONCE);
            let auth = mint_auth_token(
                get_block_height(),
                AuthTokenPreimage {
                    consumer: *contract_c.address(),
                    data: AuthorizeFnCPreimage {},
                },
            );
            contract_b
                .client()
                .authorized_fn_b(&authorizer, &contract_c, auth);
        })
    })
}

// Both test entry points call these functions with both registered contracts.

/// The authorizer calls contract B, which passes the authorizer's token on to
/// contract C.
pub fn passes_the_token_to_c(
    env: &TestEnvironmentHandle,
    b_hash: ContractHash<ContractBClient>,
    c_hash: ContractHash<ContractCClient>,
) {
    call_b(env, b_hash, c_hash, "authorizer", "authorizer").assert_success();
}

/// A caller who is not the authorizer is refused by contract B.
pub fn refuses_another_caller(
    env: &TestEnvironmentHandle,
    b_hash: ContractHash<ContractBClient>,
    c_hash: ContractHash<ContractCClient>,
) {
    let result = call_b(env, b_hash, c_hash, "mallory", "authorizer");
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotAuthorized);
}

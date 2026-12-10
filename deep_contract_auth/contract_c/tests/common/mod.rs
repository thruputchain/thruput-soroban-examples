use contract_c::{AuthorizeFnC, ContractCClient, Error};
use thruput_sdk::mintable::MintableType;
use thruput_sdk::*;

static C_NONCE: DeployNonce = DeployNonce::new(sha256_static!("CONTRACT_C_NONCE"));

type AuthorizeFnCPreimage = <AuthorizeFnC as MintableType>::Preimage;

fn user(name: &str) -> ContractAddress {
    ContractAddress::named(name)
}

/// Mints a token for `consumer`, valid through this block. The current
/// address, which in a test is the caller, is the minter.
fn mint_for(consumer: &ContractAddress) -> Signed<AuthorizeFnC> {
    mint_auth_token(
        get_block_height(),
        AuthTokenPreimage {
            consumer: *consumer,
            data: AuthorizeFnCPreimage {},
        },
    )
}

/// `minter` deploys contract C, mints a token for `consumer` (contract C if
/// `None`), and calls C for `authorizer` with the token, in one transaction.
fn call_c(
    env: &TestEnvironmentHandle,
    c_hash: ContractHash<ContractCClient>,
    minter: &str,
    authorizer: &str,
    consumer: Option<&str>,
) -> TransactResult {
    let (authorizer, consumer) = (user(authorizer), consumer.map(user));
    env.transact(|tx| {
        tx.call(&user(minter)).run(move || {
            let contract_c = c_hash.deploy(&C_NONCE);
            let auth = mint_for(&consumer.unwrap_or(*contract_c.address()));
            contract_c.client().authorized_fn_c(&authorizer, auth);
        })
    })
}

// Both test entry points call these functions with the registered contract.

/// A token that the authorizer minted for contract C passes.
pub fn accepts_the_authorizers_token(
    env: &TestEnvironmentHandle,
    c_hash: ContractHash<ContractCClient>,
) {
    call_c(env, c_hash, "authorizer", "authorizer", None).assert_success();
}

/// A token that anyone else minted is refused, even for contract C.
pub fn refuses_another_minters_token(
    env: &TestEnvironmentHandle,
    c_hash: ContractHash<ContractCClient>,
) {
    let result = call_c(env, c_hash, "mallory", "authorizer", None);
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotAuthorized);
}

/// A token minted for another contract cannot be consumed by contract C.
pub fn refuses_a_token_for_another_contract(
    env: &TestEnvironmentHandle,
    c_hash: ContractHash<ContractCClient>,
) {
    // `consume` fails in the runtime, which aborts the call.
    call_c(env, c_hash, "authorizer", "authorizer", Some("elsewhere")).assert_abort();
}

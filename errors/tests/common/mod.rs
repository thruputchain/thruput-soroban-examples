use errors::{Error, IncrementContractClient};
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("ERRORS_NONCE");

fn caller() -> ContractAddress {
    ContractAddress::named("caller")
}

/// Deploys the contract and commits the block, so later transactions see it.
fn deploy(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) -> ContractAddress {
    let hash = *contract_hash;
    let address = env
        .transact(|tx| {
            tx.call(&caller())
                .run(move || deploy_contract(&NONCE, &hash))
        })
        .assert_return_as::<ContractAddress>();
    env.advance_block();
    address
}

/// Calls `increment` in its own transaction and block. `check` receives the
/// result of `try_increment`, so a test can inspect a thrown error.
fn try_increment(
    env: &TestEnvironmentHandle,
    address: ContractAddress,
    check: impl FnOnce(Result<u32, CallError>) + std::panic::UnwindSafe + 'static,
) {
    env.transact(|tx| {
        tx.call(&caller())
            .run(move || check(IncrementContractClient::new(&address).try_increment()))
    })
    .assert_success();
    env.advance_block();
}

/// Calls `increment` in its own transaction, without catching an error.
fn increment(env: &TestEnvironmentHandle, address: ContractAddress) -> TransactResult {
    let result = env.transact(|tx| {
        tx.call(&caller())
            .run(move || IncrementContractClient::new(&address).increment())
    });
    env.advance_block();
    result
}

// Both test entry points call these functions with their registered contract.

/// The Soroban `test`: a caller that uses `try_increment` gets 1 to 5, and
/// then catches `Error::LimitReached`.
pub fn catches_limit_reached(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);

    for expected in 1..=5u32 {
        try_increment(env, address, move |result| {
            assert_eq!(result.unwrap(), expected)
        });
    }
    try_increment(env, address, |result| {
        assert_eq!(result.unwrap_err().try_as(), Some(Error::LimitReached))
    });
}

/// The Soroban `test_panic`: when the caller does not catch the error, the
/// transaction aborts with `Error::LimitReached` and the count stays at 5.
pub fn aborts_with_limit_reached(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);

    for expected in 1..=5u32 {
        assert_eq!(increment(env, address).assert_return_as::<u32>(), expected);
    }
    assert_eq!(
        increment(env, address).assert_abort_as::<Error>(),
        Error::LimitReached
    );
    assert_eq!(
        increment(env, address).assert_abort_as::<Error>(),
        Error::LimitReached
    );
}

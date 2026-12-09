use custom_types::{IncrementContractClient, IncrementError, State};
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("CUSTOM_TYPES_NONCE");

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

/// Calls `increment` in its own transaction and block.
fn increment(env: &TestEnvironmentHandle, address: ContractAddress, incr: u32) -> TransactResult {
    let result = env.transact(|tx| {
        tx.call(&caller())
            .run(move || IncrementContractClient::new(&address).increment(incr))
    });
    env.advance_block();
    result
}

fn get_state(env: &TestEnvironmentHandle, address: ContractAddress) -> State {
    env.transact(|tx| {
        tx.call(&caller())
            .run(move || IncrementContractClient::new(&address).get_state())
    })
    .assert_return_as::<State>()
}

// Both test entry points call these functions with their registered contract.

/// The Soroban test: increments of 1 and 10 return 1 and 11, and the stored
/// state records the count and the last increment.
pub fn increments_and_stores_state(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);

    assert_eq!(
        get_state(env, address),
        State {
            count: 0,
            last_incr: 0
        }
    );
    assert_eq!(increment(env, address, 1).assert_return_as::<u32>(), 1);
    assert_eq!(increment(env, address, 10).assert_return_as::<u32>(), 11);
    assert_eq!(
        get_state(env, address),
        State {
            count: 11,
            last_incr: 10
        }
    );
}

/// An increment past `u32::MAX` throws `IncrementError::Overflow` and leaves
/// the state unchanged.
pub fn rejects_overflow(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);

    assert_eq!(
        increment(env, address, u32::MAX).assert_return_as::<u32>(),
        u32::MAX
    );
    assert_eq!(
        increment(env, address, 1).assert_abort_as::<IncrementError>(),
        IncrementError::Overflow
    );
    assert_eq!(
        get_state(env, address),
        State {
            count: u32::MAX,
            last_incr: u32::MAX
        }
    );
}

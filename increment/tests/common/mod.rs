use increment::IncrementContractClient;
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("INCREMENT_NONCE");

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

fn increment(env: &TestEnvironmentHandle, address: ContractAddress) -> TransactResult {
    env.transact(|tx| {
        tx.call(&caller())
            .run(move || IncrementContractClient::new(&address).increment())
    })
}

// Both test entry points call these functions with their registered contract.

/// The Soroban test: three calls return 1, 2, and 3.
pub fn increments(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);

    for expected in 1..=3u32 {
        assert_eq!(increment(env, address).assert_return_as::<u32>(), expected);
        env.advance_block();
    }
}

/// Only one increment can land in a block. Both calls read the same committed
/// count, so the second is excluded instead of returning the same value.
pub fn allows_one_increment_per_block(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);

    assert_eq!(increment(env, address).assert_return_as::<u32>(), 1);
    increment(env, address).assert_commit_failed_nondeterministically();
    env.advance_block();

    assert_eq!(increment(env, address).assert_return_as::<u32>(), 2);
}

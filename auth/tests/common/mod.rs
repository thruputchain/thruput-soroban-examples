use auth::IncrementContractClient;
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("AUTH_NONCE");

/// Deploys the contract and commits the block, so later transactions see it.
fn deploy(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) -> ContractAddress {
    let hash = *contract_hash;
    let address = env
        .transact(|tx| {
            tx.call(&ContractAddress::named("deployer"))
                .run(move || deploy_contract(&NONCE, &hash))
        })
        .assert_return_as::<ContractAddress>();
    env.advance_block();
    address
}

/// `user` calls `increment(value)` in its own transaction and block.
fn increment(
    env: &TestEnvironmentHandle,
    address: ContractAddress,
    user: ContractAddress,
    value: u32,
) -> u32 {
    let count = env
        .transact(|tx| {
            tx.call(&user)
                .run(move || IncrementContractClient::new(&address).increment(value))
        })
        .assert_return_as::<u32>();
    env.advance_block();
    count
}

// Both test entry points call this function with their registered contract.

/// The Soroban test's calls: each user's increments add up in that user's own
/// counter, because the counter belongs to the caller.
pub fn counts_for_each_caller(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);
    let user_1 = ContractAddress::named("user_1");
    let user_2 = ContractAddress::named("user_2");

    assert_eq!(increment(env, address, user_1, 5), 5);
    assert_eq!(increment(env, address, user_1, 2), 7);
    assert_eq!(increment(env, address, user_2, 1), 1);
    assert_eq!(increment(env, address, user_1, 3), 10);
    assert_eq!(increment(env, address, user_2, 4), 5);
}

/// Two users can increment in the same block: their counters are separate
/// storage locations, so the writes do not conflict.
pub fn users_do_not_conflict(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);
    let call = |user: &str, value: u32| {
        let user = ContractAddress::named(user);
        env.transact(|tx| {
            tx.call(&user)
                .run(move || IncrementContractClient::new(&address).increment(value))
        })
    };

    assert_eq!(call("user_1", 5).assert_return_as::<u32>(), 5);
    call("user_2", 1).assert_success();
    // The same user again in the same block conflicts with its first write.
    call("user_1", 2).assert_commit_failed_nondeterministically();
}

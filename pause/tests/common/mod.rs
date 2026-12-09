use pause::PauseClient;
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("PAUSE_NONCE");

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

fn paused(env: &TestEnvironmentHandle, address: ContractAddress) -> bool {
    env.transact(|tx| {
        tx.call(&caller())
            .run(move || PauseClient::new(&address).paused())
    })
    .assert_return_as::<bool>()
}

// Both test entry points call this function with their registered contract.

/// The Soroban test: the contract starts unpaused, and `set(true)` pauses it.
pub fn pauses(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);

    assert!(!paused(env, address));

    env.transact(|tx| {
        tx.call(&caller())
            .run(move || PauseClient::new(&address).set(true))
    })
    .assert_success();
    env.advance_block();

    assert!(paused(env, address));
}

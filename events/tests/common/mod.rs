use events::{IncrementContractClient, IncrementEvent};
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("EVENTS_NONCE");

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

// Both test entry points call this function with their registered contract.

/// The Soroban test: each call returns the next count and emits one event,
/// from the contract, with the count as its payload.
pub fn emits_increment_events(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);

    for expected in 1..=3u32 {
        let result = env.transact(|tx| {
            tx.call(&caller())
                .run(move || IncrementContractClient::new(&address).increment())
        });
        assert_eq!(result.assert_return_as::<u32>(), expected);

        result.assert_event_count(1);
        let events = result.filter_events::<IncrementEvent>(&address);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].num_topics(), 1);
        assert_eq!(events[0].topic(0), Some(IncrementEvent::SIGNATURE));
        assert_eq!(events[0].payload().count, expected);

        env.advance_block();
    }
}

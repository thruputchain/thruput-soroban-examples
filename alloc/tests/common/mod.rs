use alloc_contract::AllocContractClient;
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("ALLOC_NONCE");

// Both test entry points call this function with their registered contract.

/// The Soroban test: the sums of 0..1, 0..2, and 0..5.
pub fn sums(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let result = env.transact(|tx| {
        tx.call(&ContractAddress::named("caller")).run(|| {
            let address = deploy_contract(&NONCE, contract_hash);
            let client = AllocContractClient::new(&address);

            assert_eq!(client.sum(1), 0);
            assert_eq!(client.sum(2), 1);
            assert_eq!(client.sum(5), 10);
        })
    });
    result.assert_success();
}

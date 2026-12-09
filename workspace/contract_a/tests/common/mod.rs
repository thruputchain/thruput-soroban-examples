use contract_a_interface::ContractAClient;
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("CONTRACT_A_NONCE");

fn add(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash, x: u32, y: u32) -> TransactResult {
    let hash = *contract_hash;
    env.transact(|tx| {
        tx.call(&ContractAddress::named("caller")).run(move || {
            let address = deploy_contract(&NONCE, &hash);
            ContractAClient::new(&address).add(x, y)
        })
    })
}

// Both test entry points call these functions with their registered contract.

/// `add` returns the sum.
pub fn adds(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    assert_eq!(add(env, contract_hash, 5, 7).assert_return_as::<u32>(), 12);
}

/// A sum past `u32::MAX` panics, which faults the call.
pub fn panics_on_overflow(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    add(env, contract_hash, u32::MAX, 1).assert_fault();
}

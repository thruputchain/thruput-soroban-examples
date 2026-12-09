use deployer_test_contract::{ContractClient, Error};
use thruput_sdk::*;

static NONCE: DeployNonce = DeployNonce::new(sha256_static!("DEPLOYER_TEST_CONTRACT_NONCE"));

// Both test entry points call this function with their registered contract.

/// The contract stores the value it is initialized with, and refuses a
/// second `initialize`.
pub fn initializes_once(env: &TestEnvironmentHandle, contract_hash: ContractHash<ContractClient>) {
    let result = env.transact(|tx| {
        tx.call(&ContractAddress::named("caller")).run(move || {
            let contract = contract_hash.deploy(&NONCE);
            contract.client().initialize(5);
            assert_eq!(contract.client().value(), 5);

            let error = contract.client().try_initialize(6).unwrap_err();
            assert_eq!(error.try_as(), Some(Error::AlreadyInitialized));
            assert_eq!(contract.client().value(), 5);
        })
    });
    result.assert_success();
}

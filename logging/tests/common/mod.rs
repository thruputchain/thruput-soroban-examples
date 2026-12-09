use logging::ContractClient;
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("LOGGING_NONCE");

// Both test entry points call this function with their registered contract.
//
// A test cannot read the log. To see it, run `cargo test -- --nocapture`.
// The guest build has no log.
pub fn logs_hello(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let result = env.transact(|tx| {
        tx.call(&ContractAddress::named("caller")).run(|| {
            let address = deploy_contract(&NONCE, contract_hash);
            ContractClient::new(&address).hello("Dev");
        })
    });
    result.assert_success();
    result.assert_no_events();
}

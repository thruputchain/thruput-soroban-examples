use hello_world::HelloContractClient;
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("HELLO_WORLD_NONCE");

// Both test entry points call this function with their registered contract.
pub fn says_hello(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let result = env.transact(|tx| {
        tx.call(&ContractAddress::named("test_deploy")).run(|| {
            let address = deploy_contract(&NONCE, contract_hash);
            let client = HelloContractClient::new(&address);

            let words = client.hello(String::from("Dev"));
            assert_eq!(words, vec![String::from("Hello"), String::from("Dev")]);
        })
    });
    result.assert_success();
}

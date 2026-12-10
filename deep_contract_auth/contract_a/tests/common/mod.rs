use contract_a::ContractAClient;
use contract_b::ContractBClient;
use contract_c::ContractCClient;
use thruput_sdk::*;

static A_NONCE: DeployNonce = DeployNonce::new(sha256_static!("CONTRACT_A_NONCE"));
static B_NONCE: DeployNonce = DeployNonce::new(sha256_static!("CONTRACT_B_NONCE"));
static C_NONCE: DeployNonce = DeployNonce::new(sha256_static!("CONTRACT_C_NONCE"));

/// The hashes of the three registered contracts.
pub struct Hashes {
    pub a: ContractHash<ContractAClient>,
    pub b: ContractHash<ContractBClient>,
    pub c: ContractHash<ContractCClient>,
}

// Both test entry points call this function with the registered contracts.

/// The Soroban test: contract A calls B, B calls C, and both B and C require
/// A's authorization. The call succeeds.
pub fn authorizes_the_deep_call(env: &TestEnvironmentHandle, hashes: Hashes) {
    env.transact(|tx| {
        tx.call(&ContractAddress::named("caller")).run(move || {
            let contract_a = hashes.a.deploy(&A_NONCE);
            let contract_b = hashes.b.deploy(&B_NONCE);
            let contract_c = hashes.c.deploy(&C_NONCE);

            contract_a.client().call_b(&contract_b, &contract_c);
        })
    })
    .assert_success();
}

use contract_a_interface::ContractAClient;
use contract_b::ContractBClient;
use thruput_sdk::*;

static A_NONCE: DeployNonce = DeployNonce::new(thruput_sdk::sha256_static!("CONTRACT_A_NONCE"));
static B_NONCE: DeployNonce = DeployNonce::new(thruput_sdk::sha256_static!("CONTRACT_B_NONCE"));

// Both test entry points call this function with both registered contracts.

/// The Soroban test: contract B calls contract A, which adds 5 and 7.
pub fn adds_through_contract_a(
    env: &TestEnvironmentHandle,
    a_hash: ContractHash<ContractAClient>,
    b_hash: ContractHash<ContractBClient>,
) {
    let result = env.transact(|tx| {
        tx.call(&ContractAddress::named("caller")).run(move || {
            let contract_a = a_hash.deploy(&A_NONCE);
            let contract_b = b_hash.deploy(&B_NONCE);

            contract_b.client().add_with(&contract_a, 5, 7)
        })
    });
    assert_eq!(result.assert_return_as::<u32>(), 12);
}

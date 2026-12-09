use deployer::{DeployerClient, Error};
use deployer_test_contract::ContractClient;
use thruput_sdk::*;

static DEPLOYER_NONCE: DeployNonce = DeployNonce::new(sha256_static!("DEPLOYER_NONCE"));
const SALT: SHA256Hash = SHA256Hash::new([0; 32]);

fn admin() -> ContractAddress {
    ContractAddress::named("admin")
}

/// Deploys the deployer and initializes it with `admin()`, in one
/// transaction. Commits the block.
fn deploy_deployer(
    env: &TestEnvironmentHandle,
    deployer_hash: ContractHash<DeployerClient>,
) -> Address<DeployerClient> {
    let result = env.transact(|tx| {
        tx.call(&ContractAddress::named("owner")).run(move || {
            let deployer = deployer_hash.deploy(&DEPLOYER_NONCE);
            deployer.client().initialize(&admin());
            deployer
        })
    });
    let deployer = result.assert_return_as();
    env.advance_block();
    deployer
}

/// `caller` asks the deployer to deploy the contract with `value`.
fn deploy(
    env: &TestEnvironmentHandle,
    deployer: Address<DeployerClient>,
    contract_hash: ContractHash<ContractClient>,
    caller: ContractAddress,
    value: u32,
) -> TransactResult {
    env.transact(|tx| {
        tx.call(&caller)
            .run(move || deployer.client().deploy(contract_hash, SALT, value))
    })
}

// Both test entry points call these functions with their registered contracts.

/// The Soroban test: the admin deploys the contract with the value 5, and the
/// new contract returns 5. The address is the one that the deployer's
/// address, the salt, and the code hash predict.
pub fn admin_deploys_and_initializes(
    env: &TestEnvironmentHandle,
    deployer_hash: ContractHash<DeployerClient>,
    contract_hash: ContractHash<ContractClient>,
) {
    let deployer = deploy_deployer(env, deployer_hash);

    let result = deploy(env, deployer, contract_hash, admin(), 5);
    let contract = result.assert_return_as::<Address<ContractClient>>();
    env.advance_block();

    // Predicting an address is a syscall, so it runs in a transaction.
    let (predicted, value) = env
        .transact(|tx| {
            tx.call(&admin()).run(move || {
                let predicted =
                    contract_hash.deploy_address_for(deployer.address(), &DeployNonce::new(SALT));
                (predicted, contract.client().value())
            })
        })
        .assert_return_as::<(Address<ContractClient>, u32)>();
    assert_eq!(contract, predicted);
    assert_eq!(value, 5);
}

/// Only the admin can deploy. Another caller gets `Error::NotAuthorized`.
pub fn refuses_another_caller(
    env: &TestEnvironmentHandle,
    deployer_hash: ContractHash<DeployerClient>,
    contract_hash: ContractHash<ContractClient>,
) {
    let deployer = deploy_deployer(env, deployer_hash);

    let result = deploy(
        env,
        deployer,
        contract_hash,
        ContractAddress::named("mallory"),
        5,
    );
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotAuthorized);
}

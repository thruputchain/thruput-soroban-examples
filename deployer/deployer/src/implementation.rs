//! This example demonstrates the 'factory' pattern: a contract that deploys
//! other contracts.

use deployer_test_contract::ContractClient;
use thruput_sdk::storage::Value;
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    NotAuthorized = 1,
    AlreadyInitialized = 2,
}

#[derive(Debug)]
#[thruput_sdk::storage]
pub struct Deployer {
    admin: Value<ContractAddress>,
}

#[contract(throws = Error)]
impl Deployer {
    /// Stores the administrator. Deploy and initialize in one transaction
    /// (`thruput deploy --init initialize`). A second call throws.
    pub fn initialize(&mut self, admin: &ContractAddress) {
        ensure(
            self.admin.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );
        self.admin.set_exclusive(admin);
    }

    /// Deploys the contract on behalf of the `Deployer` contract, then
    /// initializes it with `value`, in the same transaction.
    ///
    /// Only the administrator can call this.
    pub fn deploy(
        &mut self,
        code_hash: ContractHash<ContractClient>,
        salt: SHA256Hash,
        value: u32,
    ) -> Address<ContractClient> {
        ensure(get_caller() == self.admin.get(), Error::NotAuthorized);

        // Deploy the contract with the given code hash on behalf of the
        // current contract. The address comes from this contract's address,
        // the salt, and the code hash, so it does not change when the admin
        // does.
        let deployed = code_hash.deploy(&DeployNonce::new(salt));

        // Initialize it in the same transaction, so no one else can
        // initialize it first.
        deployed.client().initialize(value);

        deployed
    }
}

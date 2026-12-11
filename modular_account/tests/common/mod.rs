use modular_account::{Error, ModularAccountClient};
use std::panic::UnwindSafe;
use thruput_erc20_controls_if::{ERC20AdminClient, Policy};
use thruput_erc20_if::{ERC20Client, ERC20Error};
use thruput_erc20_metadata_if::{Name, Symbol};
use thruput_sdk::*;

static ACCOUNT_NONCE: SHA256Hash = sha256_static!("ACCOUNT_NONCE");
static EMPTY_ACCOUNT_NONCE: SHA256Hash = sha256_static!("EMPTY_ACCOUNT_NONCE");
static TOKEN_NONCE: SHA256Hash = sha256_static!("TOKEN_NONCE");

fn user(name: &str) -> ContractAddress {
    ContractAddress::named(name)
}

/// `caller` runs `f` in one transaction. The block is then committed, so the
/// next transaction sees the result.
fn act<T: WriteXDR>(
    env: &TestEnvironmentHandle,
    caller: &str,
    f: impl FnOnce() -> T + UnwindSafe,
) -> TransactResult {
    let caller = user(caller);
    let result = env.transact(|tx| tx.call(&caller).run(f));
    env.advance_block();
    result
}

/// The account and a token.
#[derive(Clone, Copy)]
struct Contracts {
    account: ContractAddress,
    token: ContractAddress,
}

/// Deploys the account with one signer, `delegate`, in one transaction. Also
/// deploys a token and mints 1000 to the account. The token stands for the
/// Soroban test's `Protected` contract: it moves the account's tokens only
/// when the account calls it.
fn setup(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) -> Contracts {
    let (account, token) = act(env, "deployer", move || {
        let account = deploy_contract(&ACCOUNT_NONCE, &account_hash);
        ModularAccountClient::new(&account).initialize(vec![user("delegate")]);

        let token = deploy_contract(&TOKEN_NONCE, &token_hash);
        ERC20AdminClient::new(&token).initialize(
            &user("deployer"),
            Name::try_from("name").unwrap(),
            Symbol::try_from("symbol").unwrap(),
            7,
            Policy {
                auth_required: false,
                auth_revocable: false,
                clawback_enabled: false,
            },
        );
        ERC20Client::new(&token).mint(&account, 1000);
        (account, token)
    })
    .assert_return_as::<(ContractAddress, ContractAddress)>();
    Contracts { account, token }
}

/// `caller` asks the account to transfer `amount` of its tokens to
/// "receiver".
fn transfer_as_account(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    caller: &str,
    amount: i128,
) -> TransactResult {
    let hash: [u8; 32] = hash_to_array!("ERC20::0.1::transfer");
    let entrypoint = ContractEntrypointID::from(<[u8; 8]>::try_from(&hash[..8]).unwrap());
    let calldata = encode_xdr(&(user("receiver"), amount)).unwrap();
    act(env, caller, move || {
        ModularAccountClient::new(&contracts.account).invoke(
            &contracts.token,
            entrypoint,
            u64::MAX,
            &calldata,
        )
    })
}

fn balance(env: &TestEnvironmentHandle, contracts: Contracts, owner: ContractAddress) -> i128 {
    act(env, "reader", move || {
        ERC20Client::new(&contracts.token).get_balance_of(&owner)
    })
    .assert_return_as()
}

// Both test entry points call these functions with their registered contracts.

/// The Soroban `test`: a registered signer acts for the account. The token
/// sees the account as its caller, and moves the account's tokens.
pub fn signer_acts_for_account(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);

    transfer_as_account(env, contracts, "delegate", 100).assert_success();
    assert_eq!(balance(env, contracts, user("receiver")), 100);
    assert_eq!(balance(env, contracts, contracts.account), 900);

    // The target's own error passes through the account.
    let result = transfer_as_account(env, contracts, "delegate", 901);
    assert_eq!(result.assert_abort_as::<ERC20Error>(), ERC20Error::TooLarge);
}

/// The Soroban `test_unknown_delegate_is_rejected`: an address that is not a
/// registered signer cannot act for the account.
pub fn refuses_unknown_delegate(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);

    let result = transfer_as_account(env, contracts, "mallory", 100);
    assert_eq!(result.assert_abort_as::<Error>(), Error::UnknownDelegate);
    assert_eq!(balance(env, contracts, contracts.account), 1000);
}

/// The Soroban `test_empty_delegates_is_rejected`: an account needs at least
/// one signer. The signers are also registered only once.
pub fn refuses_empty_delegates(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);

    let result = act(env, "deployer", move || {
        let account = deploy_contract(&EMPTY_ACCOUNT_NONCE, &account_hash);
        ModularAccountClient::new(&account).initialize(vec![])
    });
    assert_eq!(
        result.assert_abort_as::<Error>(),
        Error::InsufficientDelegates
    );

    let result = act(env, "mallory", move || {
        ModularAccountClient::new(&contracts.account).initialize(vec![user("mallory")])
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::AlreadyInitialized);
}

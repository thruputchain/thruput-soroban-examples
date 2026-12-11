use ed25519_dalek::{Signer, SigningKey};
use multisig_1_of_n_account::{AccountClient, Error};
use std::panic::UnwindSafe;
use thruput_domain_separator::transaction_signature_preimage;
use thruput_erc20_controls_if::{ERC20AdminClient, Policy};
use thruput_erc20_if::ERC20Client;
use thruput_erc20_metadata_if::{Name, Symbol};
use thruput_sdk::call::{CallOutcome, ReturnBuf, contract_call};
use thruput_sdk::types::transaction::Uniquifier;
use thruput_sdk::*;
use thruput_xdr::auth_claim::{AuthClaim_source_address_claim, AuthVerifyErrorCode};
use thruput_xdr::transaction::{DecoratedSignature, Invocation, SignedTransaction, Transaction};

static ACCOUNT_NONCE: SHA256Hash = sha256_static!("ACCOUNT_NONCE");
static TOKEN_NONCE: SHA256Hash = sha256_static!("TOKEN_NONCE");

/// The seeds of the account's two keys, and of a key that is not registered.
pub const KEY_1: [u8; 32] = [0x11; 32];
pub const KEY_2: [u8; 32] = [0x22; 32];
pub const OTHER_KEY: [u8; 32] = [0x33; 32];

pub fn user(name: &str) -> ContractAddress {
    ContractAddress::named(name)
}

fn public_key(seed: &[u8; 32]) -> PublicKey {
    PublicKey::Ed25519 {
        ed25519: Ed25519PublicKey::from(SigningKey::from_bytes(seed).verifying_key().to_bytes()),
    }
}

/// `caller` runs `f` in one transaction. The block is then committed, so the
/// next transaction sees the result.
pub fn act<T: WriteXDR>(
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
pub struct Contracts {
    pub account: ContractAddress,
    pub token: ContractAddress,
}

/// Deploys the account and registers its two keys, in one transaction. Also
/// deploys a token and mints 1000 to the account.
pub fn setup(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) -> Contracts {
    let (account, token) = act(env, "deployer", move || {
        let account = deploy_contract(&ACCOUNT_NONCE, &account_hash);
        AccountClient::new(&account).initialize(vec![public_key(&KEY_1), public_key(&KEY_2)]);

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

pub fn balance(env: &TestEnvironmentHandle, contracts: Contracts, owner: ContractAddress) -> i128 {
    act(env, "reader", move || {
        ERC20Client::new(&contracts.token).get_balance_of(&owner)
    })
    .assert_return_as()
}

/// The entrypoint of `ERC20::transfer`, and its arguments' encoding.
pub fn transfer_call(to: ContractAddress, amount: i128) -> (ContractEntrypointID, Vec<u8>) {
    let hash: [u8; 32] = hash_to_array!("ERC20::0.1::transfer");
    let entrypoint = ContractEntrypointID::from(<[u8; 8]>::try_from(&hash[..8]).unwrap());
    (entrypoint, encode_xdr(&(to, amount)).unwrap())
}

/// The call that a transaction from the account makes to move its tokens:
/// the account's `invoke` entrypoint, with a token transfer as its
/// arguments.
fn invoke_call(contracts: Contracts) -> (ContractEntrypointID, Vec<u8>) {
    let hash: [u8; 32] = hash_to_array!("Account::0.1::invoke");
    let entrypoint = ContractEntrypointID::from(<[u8; 8]>::try_from(&hash[..8]).unwrap());
    let (transfer, transfer_calldata) = transfer_call(user("receiver"), 100);
    let arguments = (
        contracts.token,
        transfer,
        u64::MAX,
        BytesM::<{ u32::MAX }>(transfer_calldata),
    );
    (entrypoint, encode_xdr(&arguments).unwrap())
}

/// `caller` makes a raw call to the account with `entrypoint` and `calldata`,
/// as a transaction's root invocation does. The account's error is passed
/// on.
fn raw_call(
    env: &TestEnvironmentHandle,
    caller: &str,
    account: ContractAddress,
    (entrypoint, calldata): (ContractEntrypointID, Vec<u8>),
) -> TransactResult {
    act(env, caller, move || {
        let mut return_buf = ReturnBuf::new();
        let outcome = contract_call(
            &account,
            entrypoint,
            u64::MAX,
            &calldata,
            &AuthHandleBuf::new(),
            InvokeFlagSet::default(),
            &mut return_buf,
            &mut AuthHandleBuf::new(),
        );
        match outcome {
            Ok(CallOutcome::Return) => {}
            Ok(CallOutcome::Abort) => contract_abort(return_buf.as_slice()),
            Err(_) => panic!("the call faulted"),
        }
    })
}

/// Whether the node would admit a transaction from the account that the key
/// with `seed` signs as the key in `slot`. The test environment's verifier
/// checks the signature against the keys that the chain has for the account.
/// With `tamper`, one byte of the signature is changed.
fn chain_accepts(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    slot: u32,
    seed: &[u8; 32],
    tamper: bool,
) -> bool {
    let height = act(env, "reader", get_block_height).assert_return_as::<BlockHeight>();
    let (entrypoint, calldata) = invoke_call(contracts);
    let tx = Transaction {
        invocation: Invocation {
            invoked_address: contracts.account,
            entrypoint,
            gas_limit: 1_000_000,
            calldata: BytesM(calldata),
        },
        uniquifier: Uniquifier {
            block_expiry_height: BlockHeight::new(*height + 100),
            nonce: 1,
        },
        contracts_to_deploy: VecM(vec![]),
        // Any registered key may sign, and one is enough.
        auth_claim: AuthClaim::kSourceAddressAuthData {
            source_address_claim: AuthClaim_source_address_claim {
                allowed_keys: (1 << multisig_1_of_n_account::MAX_SIGNERS) - 1,
                required_weight: 1,
            },
        },
    };
    let preimage = transaction_signature_preimage(&test_network_hash(), &tx).unwrap();
    let mut signature = SigningKey::from_bytes(seed).sign(&preimage).to_bytes();
    if tamper {
        signature[0] ^= 1;
    }
    let signed = SignedTransaction {
        tx,
        signatures: vec![DecoratedSignature {
            public_key_id: slot,
            signature: Signature::Ed25519 {
                ed25519: Ed25519Signature::from(signature),
            },
        }]
        .try_into()
        .unwrap(),
        pubkey_claim_key: None,
    };
    env.verify_signed_transaction_auth(&signed) == AuthVerifyErrorCode(0)
}

// Both test entry points call these functions with their registered contracts.

/// `initialize` registers each key on the account's address with weight 1,
/// and a required weight of 1.
pub fn registers_signers(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);

    let auth = env.get_snapshot_auth_data(&contracts.account).unwrap();
    assert_eq!(auth.required_weight, 1);
    for (slot, seed) in [KEY_1, KEY_2].iter().enumerate() {
        let config = auth.public_keys[slot].as_ref().unwrap();
        assert_eq!(config.key, public_key(seed));
        assert_eq!(config.max_weight, 1);
    }
    assert!(auth.public_keys[2].is_none());
}

/// The Soroban `test_1of2_success`: either key alone authorizes the account.
pub fn one_of_two_keys_signs(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);

    assert!(chain_accepts(env, contracts, 0, &KEY_1, false));
    assert!(chain_accepts(env, contracts, 1, &KEY_2, false));
}

/// The Soroban `test_1of2_unknown_signer`: a key that is not registered
/// cannot sign for the account, in a registered slot or an empty one.
pub fn refuses_unknown_signer(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);

    assert!(!chain_accepts(env, contracts, 0, &OTHER_KEY, false));
    assert!(!chain_accepts(env, contracts, 2, &OTHER_KEY, false));
}

/// The Soroban `test_1of2_failed_verification`: a signature that does not
/// verify is refused, and so is a key's signature in another key's slot.
pub fn refuses_bad_signature(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);

    assert!(!chain_accepts(env, contracts, 0, &KEY_1, true));
    assert!(!chain_accepts(env, contracts, 1, &KEY_1, false));
}

/// The keys are registered once, and the list cannot be empty.
pub fn initializes_once(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);

    let result = act(env, "mallory", move || {
        AccountClient::new(&contracts.account).initialize(vec![public_key(&OTHER_KEY)])
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::AlreadyInitialized);

    static EMPTY_NONCE: SHA256Hash = sha256_static!("EMPTY_ACCOUNT_NONCE");
    let result = act(env, "deployer", move || {
        let account = deploy_contract(&EMPTY_NONCE, &account_hash);
        AccountClient::new(&account).initialize(vec![])
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::InvalidSigners);
}

/// A contract or another account that calls `invoke` is refused: only a
/// transaction from the account itself can use it.
pub fn refuses_call_from_another_address(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);

    let (entrypoint, calldata) = transfer_call(user("mallory"), 1000);
    let result = act(env, "mallory", move || {
        AccountClient::new(&contracts.account).invoke(
            &contracts.token,
            entrypoint,
            u64::MAX,
            &calldata,
        )
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotRootInvocation);

    // The call that the admission tests sign reaches `invoke` too, so its
    // entrypoint and arguments are the real ones.
    let result = raw_call(env, "mallory", contracts.account, invoke_call(contracts));
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotRootInvocation);
    assert_eq!(balance(env, contracts, contracts.account), 1000);
}

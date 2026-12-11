use account::{AccountContractClient, Error};
use ed25519_dalek::{Signer, SigningKey};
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

/// The seeds of the account's two keys.
pub const KEY_1: [u8; 32] = [0x11; 32];
pub const KEY_2: [u8; 32] = [0x22; 32];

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
    pub token: Address<ERC20Client>,
}

/// Deploys the account and registers its two keys, in one transaction. Also
/// deploys a token and mints 20000 to the account.
pub fn setup(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) -> Contracts {
    let (account, token) = act(env, "deployer", move || {
        let account = deploy_contract(&ACCOUNT_NONCE, &account_hash);
        AccountContractClient::new(&account)
            .initialize(vec![public_key(&KEY_1), public_key(&KEY_2)]);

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
        ERC20Client::new(&token).mint(&account, 20_000);
        (account, token)
    })
    .assert_return_as::<(ContractAddress, ContractAddress)>();
    Contracts {
        account,
        token: token.into(),
    }
}

/// A claim that the transaction's signers have `weight`. Each of the
/// account's signers has weight 1, so the weight is the number of signers.
pub fn claim(weight: u32) -> AuthClaim {
    AuthClaim::kSourceAddressAuthData {
        source_address_claim: AuthClaim_source_address_claim {
            allowed_keys: (1 << account::MAX_SIGNERS) - 1,
            required_weight: weight,
        },
    }
}

/// The call that a transaction from the account makes to move its tokens:
/// the account's `transfer` entrypoint and its arguments.
fn transfer_call(contracts: Contracts) -> (ContractEntrypointID, Vec<u8>) {
    let hash: [u8; 32] = hash_to_array!("AccountContract::0.1::transfer");
    let entrypoint = ContractEntrypointID::from(<[u8; 8]>::try_from(&hash[..8]).unwrap());
    let arguments = (contracts.token, user("receiver"), 100i128);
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

/// Whether the node would admit a transaction from the account that claims
/// `weight` and that each `(slot, seed)` in `signers` signs. The test
/// environment's verifier checks the signatures and weights against the keys
/// that the chain has for the account.
fn chain_accepts(
    env: &TestEnvironmentHandle,
    contracts: Contracts,
    signers: &[(u32, &[u8; 32])],
    weight: u32,
) -> bool {
    let height = act(env, "reader", get_block_height).assert_return_as::<BlockHeight>();
    let (entrypoint, calldata) = transfer_call(contracts);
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
        auth_claim: claim(weight),
    };
    let preimage = transaction_signature_preimage(&test_network_hash(), &tx).unwrap();
    let signatures: Vec<DecoratedSignature> = signers
        .iter()
        .map(|(slot, seed)| DecoratedSignature {
            public_key_id: *slot,
            signature: Signature::Ed25519 {
                ed25519: Ed25519Signature::from(
                    SigningKey::from_bytes(seed).sign(&preimage).to_bytes(),
                ),
            },
        })
        .collect();
    let signed = SignedTransaction {
        tx,
        signatures: signatures.try_into().unwrap(),
        pubkey_claim_key: None,
    };
    env.verify_signed_transaction_auth(&signed) == AuthVerifyErrorCode(0)
}

// Both test entry points call these functions with their registered contracts.

/// The node admits a transaction at the weight that its signers reach. One
/// signer can claim weight 1. Weight 2, which the policy reads as "every
/// signer", needs both signatures.
pub fn admits_by_signed_weight(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);

    assert!(chain_accepts(env, contracts, &[(0, &KEY_1)], 1));
    assert!(chain_accepts(env, contracts, &[(1, &KEY_2)], 1));
    assert!(!chain_accepts(env, contracts, &[(0, &KEY_1)], 2));
    assert!(chain_accepts(
        env,
        contracts,
        &[(0, &KEY_1), (1, &KEY_2)],
        2
    ));
}

/// Another address that calls the account's methods is refused: only a
/// transaction from the account carries its signers.
pub fn refuses_calls_from_another_address(
    env: &TestEnvironmentHandle,
    account_hash: SHA256Hash,
    token_hash: SHA256Hash,
) {
    let contracts = setup(env, account_hash, token_hash);
    let account = move || AccountContractClient::new(&contracts.account);

    let result = act(env, "mallory", move || {
        account().transfer(&contracts.token, &user("mallory"), 1)
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotRootInvocation);
    let result = act(env, "mallory", move || {
        account().add_limit(contracts.token.address(), 0)
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotRootInvocation);
    let result = act(env, "mallory", move || {
        account().initialize(vec![public_key(&[0x33; 32])])
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::AlreadyInitialized);

    // The call that the admission test signs reaches `transfer` too, so its
    // entrypoint and arguments are the real ones.
    let result = raw_call(env, "mallory", contracts.account, transfer_call(contracts));
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotRootInvocation);
}

/// The signers must be different keys, and there must be 1 to 21 of them.
pub fn refuses_invalid_signers(env: &TestEnvironmentHandle, account_hash: SHA256Hash) {
    let initialize = |signers: Vec<PublicKey>| {
        act(env, "deployer", move || {
            let account = deploy_contract(&ACCOUNT_NONCE, &account_hash);
            AccountContractClient::new(&account).initialize(signers);
        })
    };

    let result = initialize(vec![public_key(&KEY_1), public_key(&KEY_1)]);
    assert_eq!(result.assert_abort_as::<Error>(), Error::InvalidSigners);
    let result = initialize(vec![]);
    assert_eq!(result.assert_abort_as::<Error>(), Error::InvalidSigners);
    initialize(vec![public_key(&KEY_1), public_key(&KEY_2)]).assert_success();
}

# Multisig 1-of-n account

An account that any one of its keys can authorize. It can hold up to 21 keys.

On Thruput, the protocol does the signature check. The contract registers its
keys on its own address, each with weight 1, and sets the required weight to
1. The node then admits a transaction from the account when one registered
key signs it. The contract's `invoke` method makes a call as the account.

The tests use the [token port](../token/README.md) as a contract for the
account to call. Read [simple_account](../simple_account/README.md) first.

Source: [soroban-examples/multisig_1_of_n_account](https://github.com/stellar/soroban-examples/tree/53536cf/multisig_1_of_n_account)

## Test and build

```sh
make test
```

`make build` builds the token first, because the guest tests load its
artifact. Expected: seven native tests and six RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test_registers_signers` | `initialize` registers both keys on the address with weight 1, and a required weight of 1. |
| `test_1of2_success` | The Soroban test: the node admits a transaction that either key signs. |
| `test_1of2_unknown_signer` | The Soroban test: a key that is not registered cannot sign for the account. |
| `test_1of2_failed_verification` | The Soroban test: a signature that does not verify is refused, and so is one key's signature in the other key's slot. |
| `test_initializes_once` | A second `initialize` throws `Error::AlreadyInitialized`, and an empty key list throws `Error::InvalidSigners`. |
| `test_call_from_another_address` | Another address that calls `invoke` gets `Error::NotRootInvocation`. |
| `test_root_invocation_moves_tokens` | A transaction from the account moves its tokens through `invoke`. Native only. |

The admission tests sign real transactions and check them with the test
environment's verifier (`verify_signed_transaction_auth`), against the keys
that the chain holds for the account.

`test_root_invocation_moves_tokens` is native only. The test environment runs
a closure as a transaction's root frame, not the deployed code, so a test
cannot run the RV32 artifact as the root invocation. The guest tests cover
initialization, admission, and the refusal of other callers.

## Read

1. [Contract](src/implementation.rs): `initialize` registers the keys, and
   `invoke` acts for the account.
2. [Checks](tests/common/mod.rs): `chain_accepts` signs a transaction and asks
   the verifier. [test.rs](tests/test.rs) runs the checks natively and
   [test_rv32.rs](tests/test_rv32.rs) runs them in the guest.
3. thruput-examples'
   [stellar-account](https://github.com/thruputchain/thruput-examples/tree/main/contracts/stellar-account)
   is a full account with weights, thresholds, and key changes.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `__check_auth` looks up the signature's key in storage and runs `ed25519_verify` | `initialize` registers the keys with `add_address_public_key(slot, key, 1)` and `set_address_required_weight(1)`. The node verifies signatures at admission | Thruput has no `__check_auth` hook. An address holds up to 21 weighted keys, and the node admits a transaction when the signers' weights reach the required weight. 1-of-n is weight 1 for each key and a required weight of 1. |
| Any number of keys, in contract storage | 1 to 21 keys, in the address's auth data | The protocol's limit for one address. |
| Ed25519 keys only | Ed25519 or ML-DSA-65 keys (`PublicKey`) | The node verifies both schemes. The tests use Ed25519 keys. |
| A signature is `{ public_key, signature }` | A signature names its key's slot (`public_key_id`) | The transaction's auth claim lists the allowed slots. |
| `Error::UnknownSigner` from the contract | The node refuses the transaction | An unknown key fails at admission, before any contract code runs. |
| The account authorizes calls that other contracts check with `require_auth` | `invoke(target, entrypoint, gas_limit, calldata)` calls a contract as the account, and requires the root invocation | A Thruput contract sees its caller. For the account to act, its own code makes the call. A frame that is the root invocation was admitted with a registered key's signature. Any other caller gets `Error::NotRootInvocation`. |
| `__constructor(signers)` | `initialize(signers)`, once | Deploy and initialize in one transaction, so that no one else registers their keys first. |
| A `stellar-cli` plugin that signs authorizations with an Ed25519 key | Not ported | It is a tool for the Stellar CLI. |
| `test_1of2_invalid_signature_structure` | Not ported | A Thruput signature has a fixed type. |

On a network, a transaction from the account names the account as its source
address, with a source-address auth claim. The TypeScript client's
`createSourceAddressAccount` builds such an account object. See
[Authorization](https://www.thruput.network/docs/contracts/authorization/#source-address-accounts).

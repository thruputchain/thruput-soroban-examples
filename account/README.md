# Account

A multisig account with a spend policy for each token. Any one signer can
act for the account. Spending more than a token's limit, or changing a limit,
needs every signer.

On Thruput, the two parts of this are separate:

- **Authentication** is the protocol's job. The contract registers its
  signers' keys on its own address, each with weight 1. The node admits a
  transaction from the account only if its signatures reach the weight that
  the transaction claims.
- **Policy** is ordinary contract code. The account's methods read the
  claimed weight with `get_auth_claim()`, and decide what it allows. Each key
  has weight 1, so at least that many signers signed. More can sign than the
  transaction claims.

The tests use the [token port](../token/README.md) as the token. Read
[multisig_1_of_n_account](../multisig_1_of_n_account/README.md) first.

Source: [soroban-examples/account](https://github.com/stellar/soroban-examples/tree/53536cf/account)

## Test and build

```sh
make test
```

`make build` builds the token first, because the guest tests load its
artifact. Expected: four native tests and three RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test_admission` | The node admits one signer at weight 1, and needs both signatures at weight 2. The transactions are signed with real keys. |
| `test_invalid_signers` | `initialize` refuses a key that is listed twice, and an empty list: `Error::InvalidSigners`. |
| `test_calls_from_another_address` | Another address that calls the account's methods gets `Error::NotRootInvocation`, and cannot initialize it again. |
| `test_token_auth` | The Soroban test, with real token calls: one signer spends freely until the token has a limit. Adding a limit needs every signer. Then one signer spends up to the limit, and every signer spends more. Native only. |

`test_token_auth` is native only. The test environment runs a closure as a
transaction's root frame, not the deployed code, so a test cannot run the
RV32 artifact as the root invocation. The guest tests cover initialization,
admission, and the refusal of other callers.

## Read

1. [Contract](src/implementation.rs): `signed_weight` and `authorize_spend`
   are the policy. `transfer`, `adjust_allowance`, and `burn` apply it.
2. [Checks](tests/common/mod.rs) and the [native tests](tests/test.rs):
   `chain_accepts` signs a transaction and asks the verifier, and
   `as_account` runs a method as the account's root invocation.
3. thruput-examples'
   [stellar-account](https://github.com/thruputchain/thruput-examples/tree/main/contracts/stellar-account)
   is a full account with weights, thresholds, and key changes.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `__check_auth` verifies each signature against the stored signers, in order | `initialize` registers the keys on the address. The node verifies signatures at admission | Thruput has no `__check_auth` hook. See [multisig_1_of_n_account](../multisig_1_of_n_account/README.md#differences-from-the-soroban-version). |
| `__check_auth` counts the signatures: all signers means no limits | `signed_weight()` reads the transaction's claimed weight with `get_auth_claim()`. Each key has weight 1, so at least that many signers signed | The node admits the transaction only if its signatures reach the claimed weight. So the claim is proof of how many signers signed. |
| The policy inspects the `auth_context`: each call that the account authorizes, by contract, function name, and arguments | The policy is in the account's own methods: `transfer`, `adjust_allowance`, and `burn` | A Thruput contract sees its caller, so the account makes each call itself. There is no list of calls to inspect. The policy covers the methods that the account has. |
| Calls to other contracts are outside the policy, and any signer can authorize them | The account has no general call method | A raw call method, such as `invoke` in multisig_1_of_n_account, would let one signer call a token directly, around the limit. An account that needs one must check the target and the calldata. |
| `approve(.., amount, ..)` counts as spending `amount` | `adjust_allowance(token, spender, difference)` counts an increase as spending `difference` | Thruput allowances change by differences. A decrease is always allowed. |
| The limit is for each authorization, which can cover several calls | The limit is for each call | A simplification in both. Soroban's comment says that real limits should be time-based. |
| `add_limit` requires the account's own authorization, which the policy allows only with every signer | `add_limit` requires that every signer signed | The same rule. |
| `AccError::NotEnoughSigners`, `BadSignatureOrder`, `UnknownSigner`, `NegativeAmount` | `Error::NotEnoughSigners`, and the new `NotRootInvocation`, `AlreadyInitialized`, `InvalidSigners` | The node refuses bad signatures and unknown signers at admission. The token refuses a negative amount. |
| Ed25519 keys | Ed25519 or ML-DSA-65 keys (`PublicKey`) | The node verifies both schemes. |
| `__constructor(signers)` | `initialize(signers)`, once | Deploy and initialize in one transaction. |

The methods require the root invocation: a frame with no caller, in a
transaction from the account. A call from any other address gets
`Error::NotRootInvocation`, because it does not carry the account's signers.

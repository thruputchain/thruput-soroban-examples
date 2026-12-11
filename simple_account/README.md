# Simple account

Soroban's example is a contract that makes an account owned by one Ed25519
key. Thruput needs no contract for this: an account owned by one key is built
into the protocol. This example has no code. It shows how the Soroban contract
maps to a Thruput pubkey account.

Source: [soroban-examples/simple_account](https://github.com/stellar/soroban-examples/tree/53536cf/simple_account)

## The Thruput way

```sh
thruput keys generate alice
```

The command prints the key and its account address. The address is derived
from a hash of the public key and a nonce, so the account exists as soon as
the key does. Nothing is deployed. The account address is the one to fund.

```text
[ok] Generated ed25519 key `alice`
  public key: GAE5M2PW4UU362LNNJ4VNGFSSIQ2WHERTBWSJ5RMEC2RMRWT7QD7DRYD
  account address: BAcCVSPpKA42FoKVKqVKVSykBMZRdpSiXddcturVgdn3
```

Fund the address, and the key can sign transactions from it:
`thruput balance`, `thruput transfer`, and `thruput call` use it. See
[Keys and wallets](https://www.thruput.network/docs/cli/wallets/).

## How it works

- A transaction from a pubkey account carries the public key and one
  signature. The node checks that the account address is derived from the key
  and that the signature is valid, before any contract code runs.
- The account has no code of its own. When it is the root of a transaction,
  the runtime runs the network's DefaultWallet contract for it, which makes
  the calls that the transaction asks for.
- A contract that the account calls sees the account's address as
  `get_caller()`.

See [Authorization](https://www.thruput.network/docs/contracts/authorization/#pubkey-accounts).

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| A contract with `__constructor(public_key)`, which stores the owner key | No contract. The account address is derived from the key | Thruput authenticates accounts at transaction admission, in the protocol. |
| `__check_auth(signature_payload, signature, auth_context)`, which the host calls for each `require_auth` of the account, and which runs `ed25519_verify` | The node verifies the transaction's signature against the key before execution | Thruput has no `__check_auth` hook. A contract cannot replace the admission check. |
| The owner signs each authorization payload | The owner signs the transaction | A Thruput signature covers the whole transaction, on one network. |
| The test calls `__check_auth` with a signed payload | No test: there is no contract code | The CLI output above was checked with CLI 0.49.1. |

For an account with several keys, see
[multisig_1_of_n_account](../multisig_1_of_n_account/README.md). For an
account with a policy, see [account](../account/README.md). For a key that
signs off chain for a contract to verify, see
[atomic_swap](../atomic_swap/README.md).

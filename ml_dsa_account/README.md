# ML-DSA account

Soroban's example is a contract that makes an account owned by one ML-DSA-65
key (FIPS 204), a post-quantum signature scheme. Thruput needs no contract
for this: ML-DSA-65 is one of the two signature schemes that the protocol
accepts for accounts. This example has no code. It shows how the Soroban
contract maps to a Thruput pubkey account.

Source: [soroban-examples/ml_dsa_account](https://github.com/stellar/soroban-examples/tree/53536cf/ml_dsa_account)

## The Thruput way

```sh
thruput keys generate carol --scheme mldsa65
```

The command prints a hash of the public key and the account address. The
address is derived from that hash and a nonce, so the two values differ.
Nothing is deployed. The account address is the one to fund.

```text
[ok] Generated mldsa65 key `carol`
  public key: mldsa65 key hash EhaL32ktPtn316urV78cd483UcJzLy3LdPenJf5zErxa
  account address: 2i4UszBtUA9f7cBdBCH8MThB369b1cLQDjrEfZvKtA7r
```

Fund the address, and the key signs transactions from it: `thruput balance`,
`thruput transfer`, and `thruput call` work as with an Ed25519 key. See
[Keys and wallets](https://www.thruput.network/docs/cli/wallets/#ml-dsa-65-keys).

## How it works

As for an Ed25519 key, in [simple_account](../simple_account/README.md): the
node checks the key and the signature at transaction admission. Two details
differ:

- The public key's encoding includes its scheme, so the same bytes as an
  Ed25519 key and as an ML-DSA-65 key give different addresses.
- ML-DSA-65 signing is randomized by default, so two valid signatures over
  one transaction can differ. The transaction hash does not include
  signatures, so it stays the same.

ML-DSA-65 keys also work as registered keys of an account with several keys
(see [multisig_1_of_n_account](../multisig_1_of_n_account/README.md)), and a
contract can verify an ML-DSA-65 signature with
`thruput_sdk::crypto::verify_signature`.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| A contract with `__constructor(public_key)` and `__check_auth`, which calls the ML-DSA-65 host function from protocol 30 | No contract. A pubkey account with an ML-DSA-65 key | Thruput authenticates accounts at transaction admission, and ML-DSA-65 is a built-in scheme. |
| A 1,952-byte public key and a 3,309-byte signature | The same sizes | Both use ML-DSA-65 from FIPS 204. |
| A `CONTEXT` constant, empty by default, which an application can set to bind signatures to it. A test checks that another context fails | Pure ML-DSA with an empty context, always | A Thruput signature is bound to its use by the signed bytes: a domain separator and the network hash. |
| Tests: a valid signature, another key, another payload, another context | No tests: there is no contract code | The CLI output above was checked with CLI 0.49.1. |

Signed operations (`SignedOp`), which a contract verifies, accept only
Ed25519 keys today, so an ML-DSA-65 account cannot sign the orders in
[atomic_swap](../atomic_swap/README.md).

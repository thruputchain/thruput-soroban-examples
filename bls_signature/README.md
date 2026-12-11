# BLS signature

Not ported. Status on 2026-12-11.

Soroban's example is a custom account that several signers own together.
Their BLS public keys are added into one aggregate key at construction. In
`__check_auth`, the account hashes the signature payload to a point with
`hash_to_g2`, and checks the aggregate signature with a pairing check on
BLS12-381 (`FastAggregateVerify`). Two things stop a port: Thruput has no
`__check_auth` hook, and no host function for BLS12-381.

Source: [soroban-examples/bls_signature](https://github.com/stellar/soroban-examples/tree/53536cf/bls_signature)

## The account part

Thruput authenticates an account when it admits a transaction, before any
contract code runs. It accepts Ed25519 and ML-DSA-65 signatures. A contract
cannot replace that check, so a BLS key cannot sign a Thruput transaction.

For an account that several keys own, Thruput has source-address accounts
with up to 21 weighted keys. See
[multisig_1_of_n_account](../multisig_1_of_n_account/README.md). For an
account with its own policy, see [account](../account/README.md).

## The curve part

A contract could check a BLS signature that it receives as an argument, with
the arkworks crates in the contract, as in
[import_ark_bn254](../import_ark_bn254/README.md). In the guest, a product of
2 BLS12-381 pairings, which is the core of the check, costs about 131 million
gas. The limit for one transaction is 1 billion. `hash_to_g2` adds to that,
and was not measured.

That contract would differ from Soroban's in two ways:

- It would check a signature on a message that it receives, not authorize the
  transaction. It must reject a signature that it already accepted, for
  example with a nonce in the message.
- The pairing code needs more than the default 64 KiB of guest memory, and
  Futurenet allows only 64 KiB. GH-840 tracks this.

The core team is discussing host functions for pairing curves.

## Differences from the Soroban version

| Soroban | Thruput today | Why |
| --- | --- | --- |
| A custom account with `__check_auth` | Account keys checked at admission: Ed25519 or ML-DSA-65, up to 21 weighted keys | Thruput has no `__check_auth` hook. See the [account](../account/README.md) port. |
| `env.crypto().bls12_381()`: `hash_to_g2` and `pairing_check` | No BLS12-381 host function. The arkworks crates in the contract, as in [import_ark_bn254](../import_ark_bn254/README.md) | Thruput's runtime has only Ristretto255 curve arithmetic. |
| One aggregate public key, stored at construction | No port | See above. |

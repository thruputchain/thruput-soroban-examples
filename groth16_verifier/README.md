# Groth16 verifier

Not ported. Status on 2026-12-11.

Soroban's example has two contracts that verify Groth16 zero-knowledge
proofs, one over BLS12-381 and one over BN254. Each `verify_proof` uses the
host's curve functions: a multi-scalar multiplication over the public inputs,
then a pairing check. Thruput has no host function for a pairing curve, so
this example cannot be ported the same way.

Source: [soroban-examples/groth16_verifier](https://github.com/stellar/soroban-examples/tree/53536cf/groth16_verifier)

## What Thruput has today

| Host function | Use |
| --- | --- |
| `crypto::ristretto255_msm` (experimental) | Multi-scalar multiplication on Ristretto255. No pairing. |
| `crypto::verify_signature` | Ed25519 and ML-DSA-65 signatures. |
| `crypto::sha256` | The only hash. |

The core team is discussing host functions for pairing curves.

## What is possible without a host function

A contract can run the pairing as its own code, with the arkworks crates. The
[import_ark_bn254](../import_ark_bn254/README.md) port does this. In the
guest, a product of 4 BN254 pairings, which is the core of a Groth16 check,
costs about 141 million gas. The limit for one transaction is 1 billion. The
multi-scalar multiplication over the public inputs adds to that, and was not
measured.

Two things stop a port today:

- The pairing code needs more than the default 64 KiB of guest memory, and
  Futurenet allows only 64 KiB. GH-840 tracks this.
- A verifier written as contract code is a different example from Soroban's,
  and needs its own review. A port should wait for the core team's decision
  on host functions.

## Proofs that work today

Proofs over Ristretto255 need only the MSM host function. thruput-examples
[commitments](https://github.com/thruputchain/thruput-examples/tree/main/contracts/commitments)
verifies Schnorr proofs and Bulletproofs range proofs this way. The proofs are
made off chain, and the contract checks them. These proofs need no trusted
setup, but they are larger and slower to check than a Groth16 proof.

## Differences from the Soroban version

| Soroban | Thruput today | Why |
| --- | --- | --- |
| `env.crypto().bls12_381()` and `env.crypto().bn254()`: point operations, MSM, and `pairing_check` | No pairing host function. The arkworks crates in the contract, as in [import_ark_bn254](../import_ark_bn254/README.md) | Thruput's runtime has only Ristretto255 curve arithmetic. |
| Verification keys and proofs from Circom, Gnark, Arkworks, and Noname, in snarkjs JSON | No port | See above. |

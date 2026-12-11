# Import ark-bn254

A contract that imports the [arkworks](https://arkworks.rs) BN254 crates and
runs a pairing. `mock_verify` pairs a point of each group and returns whether
the result is 1. It is not a real proof system: it shows that a pairing runs
in a contract.

Thruput has no host function for BN254 or any other pairing curve. The whole
pairing runs as contract code in the RV32 guest, and costs about 78 million
gas. The limit for one transaction is 1 billion.

Source: [soroban-examples/import_ark_bn254](https://github.com/stellar/soroban-examples/tree/53536cf/import_ark_bn254)

## Test and build

```sh
make test
```

Expected: three native tests and three RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test_random_points` | The Soroban test: two random points do not pair to 1. It checks that the call uses less gas than the limit of a transaction, and the guest test prints the gas. |
| `test_identity_pairs_to_one` | A pairing with the identity point is 1. |
| `test_invalid_point` | Bytes that are not a point on the curve throw `Error::InvalidPoint`. |

Run `thruput test -- --nocapture` to see the gas:

```text
RV32 mock_verify: 77814238 gas
```

Native contract code is not metered, so only the guest test measures the
pairing. Soroban's native test is the same: it reports about 12,000 CPU
instructions.

To deploy to a local node, use the local profile, which raises the node's
memory limit (see below):

```sh
thruput test --integration --profile local
```

## Limits

The pairing needs two settings that differ from the scaffold:

| Limit | Default | This contract | Setting |
| --- | --- | --- | --- |
| Code | 256 KiB on a chain | 471 KB at `opt-level = 3`, 48 KB at `opt-level = "z"` | `[profile.release.package."*"]` in [Cargo.toml](Cargo.toml). Most of the code is in the arkworks crates, so the setting covers every package. |
| Guest memory | 64 KiB, and a chain allows 64 KiB | 96 KiB. 80 KiB faults with no cause. | `initial_memory_bytes` in [Cargo.toml](Cargo.toml). The guest tests raise the test environment's limit with `with_max_rv32_memory_bytes`, and [thruput.toml](thruput.toml) raises the local node's limit with `max_rv32_memory_bytes`. |

Futurenet allows 64 KiB of guest memory (checked on 2026-12-11 with
`getChainConfig`), so it refuses this contract: "declares 98304 bytes of
guest memory; limit is 65536". GH-840 tracks the memory default.

## What this means for proof systems

A pairing is the expensive part of a Groth16 proof check and a BLS signature
check. With a temporary contract built the same way, the costs in the guest
were:

| Operation | Gas |
| --- | --- |
| 1 BN254 pairing | about 78 million |
| A product of 4 BN254 pairings, the core of a Groth16 check | about 141 million |
| 1 BLS12-381 pairing | about 102 million |
| A product of 2 BLS12-381 pairings, the core of a BLS signature check | about 131 million |

All are well under the 1 billion gas limit of a transaction. Gas costs no
tokens on Thruput, but a transaction must hold unlocked native tokens for the
gas limit that it declares: one ten-millionth of a token for each unit of
gas, so about 14 tokens for 141 million gas. Read
[Compute, Capacity & Storage](https://www.thruput.network/docs/architecture/storage-economics/).

The [groth16_verifier](../groth16_verifier/README.md) and
[bls_signature](../bls_signature/README.md) READMEs explain what else those
examples need.

## Read

1. [Contract](src/implementation.rs): `mock_verify` decodes the two points and
   runs the pairing.
2. [Checks](tests/common/mod.rs): the shared tests, and the gas measurement.
   [test.rs](tests/test.rs) runs them natively and
   [test_rv32.rs](tests/test_rv32.rs) runs them in the guest.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `MockProof { g1: BytesN<64>, g2: BytesN<128> }` | `MockProof { g1: [u8; 64], g2: [u8; 128] }` | Thruput uses Rust's types. |
| `unwrap()` on a point that does not decode | `Error::InvalidPoint` | A guest panic has no message, so a typed error keeps the result clear. |
| Soroban's Wasm test turns off the budget and resource limits, because the pairing is "too expensive to run with production budget and mainnet resource limits". It uses about 560 million CPU instructions, over the 100 million budget of the default test environment | The guest test checks that the gas is under the network's limit for a transaction | The pairing fits in one transaction. The two numbers use different units, so do not compare them directly. |
| `stellar contract optimize` makes the Wasm smaller | `opt-level = "z"` for every package | The code limit applies to the RV32 artifact. |
| No memory setting | 96 KiB of guest memory, declared by the contract | See [Limits](#limits). |
| Has a BN254 host function too, which this example does not use | No pairing host function | The example shows the arkworks way, which works on both. |

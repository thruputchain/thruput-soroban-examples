# Thruput ports of the Soroban examples

This repository ports the [Soroban example contracts](https://github.com/stellar/soroban-examples)
to Thruput. Each folder has the same name as its Soroban source, so you can
read the two versions side by side.

The ports follow soroban-examples at commit
[`53536cf`](https://github.com/stellar/soroban-examples/tree/53536cf)
(2026-12-08, soroban-sdk 30). Each example README links to its source at that
commit.

A port keeps the method names, the behavior, and the test cases of its source
where Thruput allows it. When Thruput works differently, the example README
lists each difference and the reason for it.

> [!WARNING]
> These are teaching examples. They are not audited, and you must not use them
> in production.

## Layout

Each example is a standalone project made with `thruput new`. It has its own
toolchain, build configuration, and dependency pins. No Cargo workspace spans
the examples.

- An example with several contracts is one Cargo workspace with one member
  for each contract: `cross_contract`, `workspace`, `deployer`, and
  `deep_contract_auth`. The example's README lists the members.
- An example that uses another example's contract depends on it by path. Many
  examples use the `token` port in their tests, so `make build` builds
  `token` first. The tests load that artifact from the other example's
  `target` folder, so do not set `CARGO_TARGET_DIR`.

| File | Purpose |
| --- | --- |
| `src/implementation.rs` | The contract |
| `src/lib.rs`, `src/main.rs` | Crate setup and the RV32 entrypoint wrapper |
| `tests/common/mod.rs` | Behavior checks that the native and RV32 tests share |
| `tests/test.rs` | Runs the checks with the native executor |
| `tests/test_rv32.rs` | Runs the checks against the compiled RV32 artifact |
| `Makefile` | The same targets as the Soroban examples: `build`, `test`, `fmt`, `clean` |

## Prerequisites

- The [Thruput CLI](https://www.thruput.network/docs/start/getting-started/)
- [rustup](https://rustup.rs/). Cargo installs the toolchain that each
  example's `rust-toolchain.toml` selects.

## Build and test an example

```sh
cd hello_world
make test
```

`make test` in the repository root does the same for every example.

`make test` builds the RV32 artifact with `thruput build`. It then runs the
checks two times: natively with `cargo test`, and in the RV32 guest with
`thruput test`. A pass on the native path does not prove that the guest works,
so both must pass.

## Examples

| Example | Status |
| --- | --- |
| [hello_world](hello_world/README.md) | Ported |
| [increment](increment/README.md) | Ported |
| [events](events/README.md) | Ported |
| [errors](errors/README.md) | Ported |
| [logging](logging/README.md) | Ported |
| [custom_types](custom_types/README.md) | Ported |
| [other_custom_types](other_custom_types/README.md) | Ported |
| [alloc](alloc/README.md) | Ported |
| [cross_contract](cross_contract/README.md) | Ported |
| [workspace](workspace/README.md) | Ported |
| [pause](pause/README.md) | Ported |
| [increment_with_pause](increment_with_pause/README.md) | Ported |
| [auth](auth/README.md) | Ported |
| [deployer](deployer/README.md) | Ported |
| [token](token/README.md) | Ported |
| [mint-lock](mint-lock/README.md) | Ported |
| [timelock](timelock/README.md) | Ported |
| [single_offer](single_offer/README.md) | Ported |
| [liquidity_pool](liquidity_pool/README.md) | Ported |
| [deep_contract_auth](deep_contract_auth/README.md) | Ported |
| [merkle_distribution](merkle_distribution/README.md) | Ported |
| [atomic_swap](atomic_swap/README.md) | Ported |
| [atomic_multiswap](atomic_multiswap/README.md) | Ported |
| [simple_account](simple_account/README.md) | No code: a built-in pubkey account |
| [ml_dsa_account](ml_dsa_account/README.md) | No code: a built-in pubkey account |
| [ttl](ttl/README.md) | No code: Thruput storage has no TTL |
| [groth16_verifier](groth16_verifier/README.md) | Not ported: no pairing host function |
| [bls_signature](bls_signature/README.md) | Not ported: no `__check_auth` hook and no BLS12-381 host function |
| [multisig_1_of_n_account](multisig_1_of_n_account/README.md) | Ported |
| [account](account/README.md) | Ported |
| [modular_account](modular_account/README.md) | Ported |
| [increment_with_fuzz](increment_with_fuzz/README.md) | Ported |
| [fuzzing](fuzzing/README.md) | Ported |
| [import_ark_bn254](import_ark_bn254/README.md) | Ported. Needs 96 KiB of guest memory, which Futurenet does not allow yet. |
| [upgradeable_contract](https://github.com/stellar/soroban-examples/tree/53536cf/upgradeable_contract) | Not ported: Thruput cannot replace a deployed contract's code yet |
| [eth_abi](https://github.com/stellar/soroban-examples/tree/53536cf/eth_abi) | Not ported: it shows a `no_std` crate in a contract, as [alloc](alloc/README.md) and [import_ark_bn254](import_ark_bn254/README.md) do |
| [privacy-pools](https://github.com/stellar/soroban-examples/tree/53536cf/privacy-pools) | Not ported: a research prototype that needs Groth16 and Poseidon |

## License

[Apache-2.0](LICENSE). The examples are adapted from
[stellar/soroban-examples](https://github.com/stellar/soroban-examples), which
is also licensed under Apache-2.0. Each example was changed for Thruput, and
its README lists the differences from its source.

## Read more

- [Coming from Stellar and Soroban](https://www.thruput.network/docs/architecture/coming-from/stellar/)
- [Thruput documentation](https://www.thruput.network/docs/)

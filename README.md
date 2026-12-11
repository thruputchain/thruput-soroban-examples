# Thruput ports of the Soroban examples

This repository ports the [Soroban example contracts](https://github.com/stellar/soroban-examples)
to Thruput. Each folder has the same name as its Soroban source, so you can
read the two versions side by side.

A port keeps the method names, the behavior, and the test cases of its source
where Thruput allows it. When Thruput works differently, the example README
lists each difference and the reason for it.

> [!WARNING]
> These are teaching examples. They are not audited, and you must not use them
> in production.

## Layout

Each example is a standalone project made with `thruput new`. It has its own
toolchain, build configuration, and dependency pins. There is no shared Cargo
workspace. An example with several contracts, such as `cross_contract` or
`deployer`, has one project for each contract, in folders that the example's
README lists. The `workspace` example is the exception: it is one Cargo
workspace, because that is what it teaches.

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

## Read more

- [Coming from Stellar and Soroban](https://www.thruput.network/docs/architecture/coming-from/stellar/)
- [Thruput documentation](https://www.thruput.network/docs/)

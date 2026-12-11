# Alloc

`sum(count)` puts the numbers `0..count` into a heap-allocated vector, then
returns their sum. The contract stores no state.

Source: [soroban-examples/alloc](https://github.com/stellar/soroban-examples/tree/53536cf/alloc)

## Test and build

```sh
make test
```

Expected: the native test `test` and the RV32 guest test `test_rv32` pass.
`sum(1)`, `sum(2)`, and `sum(5)` return 0, 1, and 10.

## Read

1. [Contract](src/implementation.rs): `AllocContract::sum`.
2. [Checks](tests/common/mod.rs): the shared test. [test.rs](tests/test.rs)
   runs it natively and [test_rv32.rs](tests/test_rv32.rs) runs it in the
   guest.

## Guest memory

The guest has 64 KiB of memory by default. That is also the default network
limit, `max_rv32_memory_bytes`. In the guest, `sum(2048)` succeeds and
`sum(2049)` faults with no message: the vector grows from 8 KiB to 16 KiB, and
the allocation fails.

A contract can declare more memory with `initial_memory_bytes` under
`[package.metadata.thruput]` in `Cargo.toml`. A network refuses the contract if
the value is above its `max_rv32_memory_bytes`. On a local node, raise the
limit with `thruput node --network-config max_rv32_memory_bytes=<size>`.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| Package `soroban-alloc-contract` | Package `alloc-contract`, in the folder `alloc` | `thruput new` refuses the name `alloc`, because it shadows Rust's `alloc` crate. |
| `soroban-sdk` with the `alloc` feature | The guest `thruput-sdk` dependency has the `alloc` feature | Both SDKs need the feature for heap allocation. |
| `sum(_env: Env, count: u32)` | `sum(count: u32)` | Thruput methods have no `Env`. The contract has no storage, so `sum` takes no `self`. |
| `sum += i`, with `overflow-checks = true` | `sum.checked_add(i).unwrap()` | Thruput release builds wrap on overflow. `checked_add` and `unwrap` panic instead, as `+=` does in Soroban. With 64 KiB, the guest runs out of memory long before the sum can overflow, at about `count = 92682`. |
| About 40 MiB of memory for each transaction, a network setting | 64 KiB for each contract by default | See [Guest memory](#guest-memory). |
| The test prints `env.logs()` | No log output | The contract logs nothing. |

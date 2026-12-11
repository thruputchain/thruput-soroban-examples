# Hello World

The simplest contract. `hello` takes a name and returns the list
`["Hello", <name>]`. The contract stores no state.

Source: [soroban-examples/hello_world](https://github.com/stellar/soroban-examples/tree/53536cf/hello_world)

## Test and build

```sh
make test
```

Expected: the native test `test` and the RV32 guest test `test_rv32` pass. Each
test calls `hello("Dev")` and gets `["Hello", "Dev"]`.

`make build` writes the RV32 artifact to `target/thruput/hello_world.rv32a`
and the contract spec to `target/thruput/hello_world.spec.json`.

## Read

1. [Contract](src/implementation.rs): `HelloContract::hello`.
2. [Checks](tests/common/mod.rs): the shared test. [test.rs](tests/test.rs)
   runs it natively and [test_rv32.rs](tests/test_rv32.rs) runs it in the guest.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `hello(env: Env, to: String)` | `hello(to: String)` | Thruput methods have no `Env` parameter. The contract has no storage, so `hello` takes no `self`. |
| `soroban_sdk::String` and `Vec`, made with `vec![&env, ...]` | Rust's `alloc::string::String` and `alloc::vec::Vec` | Thruput contracts use the standard `alloc` types. The guest `thruput-sdk` dependency enables the `alloc` feature for them. |
| No marker | `#[contract(effect = "readOnly")]` | The contract spec declares that `hello` changes no state. |
| `env.register(HelloContract, ())` and a generated client | `deploy_contract` in a test transaction, then `HelloContractClient` | Thruput tests deploy and call the contract inside a transaction, and run the same check natively and in the RV32 guest. |

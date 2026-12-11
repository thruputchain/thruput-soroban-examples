# Cross Contract

Contract B calls contract A. `ContractA::add(x, y)` returns `x + y`.
`ContractB::add_with(contract, x, y)` calls `add` on contract A at `contract`
and returns the result.

Source: [soroban-examples/cross_contract](https://github.com/stellar/soroban-examples/tree/53536cf/cross_contract)

The example is one Cargo workspace with a member crate for each contract:

| Folder | Package | Contents |
| --- | --- | --- |
| [contract_a](contract_a/README.md) | `contract-a` | The contract that is called |
| [contract_b](contract_b/README.md) | `contract-b` | The contract that calls contract A through its generated client |

## Test and build

From this folder:

```sh
make test
```

Expected:

- Contract A: `test_add` and `test_overflow` pass natively and in the guest.
  `add(5, 7)` returns 12, and a sum past `u32::MAX` faults.
- Contract B: `test` and `test_rv32` pass. Contract B calls contract A, which
  returns 12. In `test_rv32`, both contracts run as RV32 artifacts.

`make build` builds both contracts with `thruput build -p`. Both artifacts go
to the shared `target/thruput/`, where contract B's guest test loads contract
A's. `make test` then runs `cargo test --workspace` and
`thruput test --workspace`.

## Read

1. [Contract A](contract_a/src/implementation.rs): `ContractA::add`.
2. [Contract B](contract_b/src/implementation.rs): `ContractB::add_with`,
   which calls `contract.client().add(x, y)`.
3. [Contract B's manifest](contract_b/Cargo.toml): the workspace dependency
   on contract A, and the `dev` feature that turns on contract A's `dev`.
4. [Contract B's checks](contract_b/tests/common/mod.rs): deploy both
   contracts, then call B.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `contractimport!(file = "../contract_a/target/.../contract_a.wasm")` | A workspace dependency on the `contract-a` crate | `#[contract]` generates `ContractAClient` in contract A's crate, so contract B uses it as a normal Rust dependency. Contract A's entrypoints are not in contract B's artifact, because contract B does not turn on contract A's `entrypoints` feature. |
| Two standalone crates. Contract B's `make build` builds contract A first, because `contractimport!` reads contract A's Wasm | One Cargo workspace. `make build` builds both contracts | Contract B compiles against contract A's crate, not its artifact. Only contract B's guest test loads contract A's artifact, from the shared `target`. The workspace shares one toolchain, build configuration, lockfile, and `target`. |
| `contract: Address` and `contract_a::Client::new(&env, &contract)` | `contract: &Address<ContractAClient>` and `contract.client()` | A typed address names the client that calls it, and the compiler checks that the client matches. The spec records the argument as an `address`. |
| `env.register(contract_a::WASM, ())` in the test | `register_mock_contract` in the native test, and both RV32 artifacts in the guest test | The native test runs both contracts as Rust code. The guest test runs both compiled contracts. |
| No tests for contract A | `test_add` and `test_overflow` | Each Thruput project has its own tests. |
| `checked_add(y).expect("no overflow")` | The same | It panics on overflow in both. In the guest, a panic has no message, so the fault does not show "no overflow". |

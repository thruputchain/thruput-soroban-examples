# Workspace

Several contracts developed, tested, and built side by side in one Cargo
workspace. The contracts are the same as in
[cross_contract](../cross_contract/README.md): contract A adds, and contract B
calls contract A. Here, contract B depends only on an interface crate, not on
contract A.

Source: [soroban-examples/workspace](https://github.com/stellar/soroban-examples/tree/53536cf/workspace)

| Member | Package | Contents |
| --- | --- | --- |
| [contract_a_interface](contract_a_interface/src/lib.rs) | `contract-a-interface` | The `ContractAInterface` trait. `#[contract]` generates `ContractAClient` from it. A library with no RV32 binary. |
| [contract_a](contract_a/src/implementation.rs) | `contract-a` | `ContractA`, which implements `ContractAInterface` |
| [contract_b](contract_b/src/implementation.rs) | `contract-b` | `ContractB::add_with`, which calls any contract that implements `ContractAInterface` |

The workspace root holds what every member shares: [Cargo.toml](Cargo.toml)
with the members and the pinned `thruput-sdk`, `.cargo/` with the RV32 build
settings, `rust-toolchain.toml`, `thruput.toml`, one `Cargo.lock`, and one
`target` folder.

## Test and build

From this folder:

```sh
make test
```

`make build` runs `thruput build -p contract-a` and `thruput build -p
contract-b`. In a workspace, `thruput build` needs the package. Both artifacts
go to `target/thruput/`. `make test` then runs `cargo test --workspace` and
`thruput test --workspace`, which runs the RV32 tests of each member in name
order and reports them together.

Expected:

```text
contract-a: ok (2 passed, 0 failed)
contract-b: ok (1 passed, 0 failed)
workspace: ok (3 passed, 0 failed)
```

- Contract A: `add(5, 7)` returns 12, and a sum past `u32::MAX` faults.
- Contract B: contract B calls contract A, which returns 12. The native test
  runs contract A as Rust code. The guest test runs both RV32 artifacts.

To work on one member, pass its package: `thruput test -p contract-b`, or
`thruput deploy -p contract-a`.

## Read

1. [Workspace manifest](Cargo.toml): the members and `[workspace.dependencies]`.
2. [Interface](contract_a_interface/src/lib.rs): the trait.
3. [Contract A](contract_a/src/implementation.rs): `impl ContractAInterface for ContractA`.
4. [Contract B](contract_b/src/implementation.rs) and its
   [manifest](contract_b/Cargo.toml): it depends on the interface, and on
   contract A only as a dev-dependency for its native test.
5. [Contract B's checks](contract_b/tests/common/mod.rs).

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `#[contractclient(name = "ContractAClient")]` on the trait | `#[contract(client = ContractAClient)]` on the trait | `#[contract]` generates the client from a trait. The contract spec names the interface `ContractAInterface`, with the interface crate's version. |
| `#[contractimpl] impl ContractAInterface for ContractA` | `#[contract] impl ContractAInterface for ContractA` | The same pattern. |
| `contract: Address` and `ContractAClient::new(&env, &contract)` | `contract: &Address<ContractAClient>` and `contract.client()` | A typed address names the client that calls it. |
| The release profile in the root `Cargo.toml` | The RV32 build settings and release profile in the root `.cargo/config.toml` | `thruput new` puts them there. In a workspace they move to the root, with `rust-toolchain.toml` and `thruput.toml`. |
| `stellar contract build` builds every contract | `thruput build -p <package>` for each contract | `thruput build` builds one package. `thruput test --workspace` tests every member. |
| `cargo test`, which runs only contract B's test | `cargo test --workspace` and `thruput test --workspace` | Each contract also has its own tests, natively and in the guest, as every Thruput project does. |
| One `Makefile` with `build`, `test`, `fmt`, and `clean` | The same | |

Every example in this repository with several contracts is a Cargo workspace.
This one also shares an interface crate between its members, which is what
the Soroban example teaches.

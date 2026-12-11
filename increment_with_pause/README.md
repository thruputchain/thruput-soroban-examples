# Increment with Pause

The [increment](../increment/README.md) counter, with a circuit breaker. Before
each increment, the contract asks a [pause](../pause/README.md) contract
whether it is paused. If it is, `increment` throws `Error::Paused` and the
count does not change.

Source: [soroban-examples/increment_with_pause](https://github.com/stellar/soroban-examples/tree/53536cf/increment_with_pause)

## Test and build

```sh
make test
```

`make build` builds the pause contract first, because the tests load its
artifact. Expected: five native tests and five RV32 guest tests pass.

| Test | Pause contract | What it checks |
| --- | --- | --- |
| `test_notpaused` | Mock, answers "not paused" | Three increments return 1, 2, and 3. Soroban's `test_notpaused`. |
| `test_paused` | Mock, answers "paused" | `increment` throws `Error::Paused`. Soroban's `test_paused`. |
| `test_real` | The real pause contract | Unpaused gives 1, paused throws `Paused`, unpaused again gives 2. Soroban's `test_real`. |
| `test_same_block` | The real pause contract | An increment in the same block as `set(true)` succeeds. The next block's increment throws `Paused`. |
| `test_initialize_once` | The real pause contract | A second `initialize` throws `Error::AlreadyInitialized`. |

The native tests run every contract as Rust code. The guest tests run the
compiled increment contract against the native mock or the compiled pause
contract.

## Read

1. [Contract](src/implementation.rs): the `Pause` interface, `initialize`, and
   `increment`.
2. [Checks](tests/common/mod.rs): the mock pause contract and the shared
   tests. [test.rs](tests/test.rs) runs them natively and
   [test_rv32.rs](tests/test_rv32.rs) runs them in the guest.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `#[contractclient(name = "PauseClient")] trait Pause { fn paused(env: Env) -> bool; }` | `#[contract(interface = "Pause", version = "0.1.0", client = PauseClient)] pub trait Pause { fn paused(&self) -> bool; }` | Both declare only the method they call, so the contract does not depend on the pause crate. On Thruput, the entrypoint ID comes from the interface name, its major version, and the method name. `interface` and `version` match the pause contract's, so the generated client calls it. If the pause contract moves to a new major version, change `version` here. |
| `__constructor(env, pause: Address)` | `initialize(&mut self, pause: &Address<PauseClient>)`, and `Error::AlreadyInitialized` on a second call | Thruput has no constructor. Deploy and initialize in one transaction with `thruput deploy --init initialize`, so that no one else can initialize first. |
| `PauseClient::new(&env, &pause_address).paused()` | `self.pause.get().client().paused()` | The stored address is typed with its client. |
| `Result<u32, Error>` and `Err(Error::Paused)` | `throw(Error::Paused)` | Thruput methods throw errors. |
| A pause stops the next transaction | A pause stops increments from the next block | Transactions in one block read the same committed snapshot. An increment in the same block as `set(true)` still sees the contract unpaused. `test_same_block` shows this. A circuit breaker on Thruput therefore lets the rest of that block through. |
| Two mock contracts, `notpaused::Mock` and `paused::Mock` | One test-only `MockPause` with a settable answer | One crate cannot hold two implementations of the same interface: their entrypoint symbols collide. A test registers each contract type with `env.register_mock(Type::__mock)`. |
| `contractimport!` of the built pause Wasm in `test_real` | The `pause` crate as a dev-dependency in the native test, and its RV32 artifact in the guest test | Thruput has no `contractimport!`. |
| `extend_ttl(50, 100)` and `count += 1` | Removed, and `checked_add(1).unwrap()` with an exclusive write | As in the [increment port](../increment/README.md#differences-from-the-soroban-version). |

The storage struct derives `Debug` on hosts only, because `Address` implements
`Debug` on hosts only.

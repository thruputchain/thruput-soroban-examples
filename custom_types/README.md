# Custom Types

A counter that stores a custom type. `State` holds the count and the last
increment. `increment(incr)` adds `incr` to the count and returns the new
count. `get_state` returns the whole `State`.

Source: [soroban-examples/custom_types](https://github.com/stellar/soroban-examples/tree/53536cf/custom_types)

## Test and build

```sh
make test
```

Expected: two native tests and two RV32 guest tests pass.

- `test` and `test_rv32`: increments of 1 and 10 return 1 and 11. The state
  is then `{ count: 11, last_incr: 10 }`. This is the Soroban test.
- `test_overflow` and `test_overflow_rv32`: an increment past `u32::MAX`
  panics, which faults the call, and the state does not change.

`make build` writes `State` to `target/thruput/custom_types.spec.json`, as a
struct with its two fields.

## Read

1. [Contract](src/implementation.rs): `State`, `increment`, and `get_state`.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.

## Differences from the Soroban version

The storage and the write are as in the increment port: a typed `Value`
field and an exclusive write. Its
[README](../increment/README.md#differences-from-the-soroban-version) gives
the reasons.

| Soroban | Thruput | Why |
| --- | --- | --- |
| `#[contracttype]` | `#[contract_type]` | The macro gives `State` its encoding, so it can be stored, passed, and returned. The contract spec records it as a struct. The derives are the same. |
| Instance storage under the key `STATE` | The storage field `state: Value<State>` | Thruput contracts declare their storage as typed fields. |
| `get_state(env: Env)`, also called from `increment` | `get_state(&self)`, with `#[contract(effect = "readOnly")]` | It reads storage, so it takes `&self`. The spec declares that it changes no state. |
| `state.count += incr`, with `overflow-checks = true` | `checked_add(incr).unwrap()` | Thruput release builds set `overflow-checks = false`, so `+=` wraps without an error in the guest: an increment past `u32::MAX` returns 0. `checked_add` and `unwrap` panic on overflow instead, as `+=` does in Soroban. `test_overflow_rv32` fails if you replace them with `+=`. |
| `client.get_state()` | `get_state` in a test transaction | Thruput tests call the contract inside a transaction. |

The overflow test is new. It checks the guest, where a plain `+=` would wrap.

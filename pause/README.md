# Pause

A switch that other contracts can read. `paused()` returns the stored flag,
which is `false` until it is set. `set(paused)` stores a new flag. The
[increment_with_pause](../increment_with_pause/README.md) example reads this
contract before it increments.

Source: [soroban-examples/pause](https://github.com/stellar/soroban-examples/tree/53536cf/pause)

> [!WARNING]
> Anyone can call `set`, as in the Soroban example. A real contract must allow
> only an admin, for example with
> `ensure(get_caller() == self.admin.get(), Error::NotAuthorized)`.

## Test and build

```sh
make test
```

Expected: the native test `test` and the RV32 guest test `test_rv32` pass. The
contract starts unpaused, and after `set(true)`, `paused()` returns `true`.

## Read

1. [Contract](src/implementation.rs): `Pause::paused` and `Pause::set`.
2. [Checks](tests/common/mod.rs): the shared test. [test.rs](tests/test.rs)
   runs it natively and [test_rv32.rs](tests/test_rv32.rs) runs it in the
   guest.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| Instance storage under the key `PAUSED` | The storage field `paused: Value<bool>` | Thruput contracts declare their storage as typed fields. |
| `get(&PAUSED).unwrap_or_default()` | `try_get().none_if_missing().unwrap_or_default()` | A missing flag still reads as `false`. |
| `paused(env: Env)` | `paused(&self)`, with `#[contract(effect = "readOnly")]` | The spec declares that `paused` changes no state. |
| `set` takes effect for the next transaction | `set` takes effect in the next block | Transactions in one block read the same committed snapshot. The [increment_with_pause](../increment_with_pause/README.md) example tests what this means for a contract that reads the switch. |
| `set(&PAUSED, &paused)` | `set(&paused)`, not exclusive | Two calls in one block that set the same value merge. Two calls that set different values conflict, and one is excluded. Nothing is read first, so no update can be lost. |

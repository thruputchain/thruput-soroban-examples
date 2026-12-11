# Increment

A contract with one stored counter. `increment` adds 1 to the counter, stores
it, and returns the new value. The first call returns 1.

Source: [soroban-examples/increment](https://github.com/stellar/soroban-examples/tree/53536cf/increment)

## Test and build

```sh
make test
```

Expected: two native tests and two RV32 guest tests pass.

- `test` and `test_rv32`: three calls return 1, 2, and 3. This is the Soroban
  test.
- `test_one_increment_per_block` and `test_one_increment_per_block_rv32`: when
  two calls are in the same block, the second is excluded. After the next
  block, the count is 2.

To see the log line, run `cargo test -- --nocapture`. Each call prints
`count: <value before the increment>`.

## Read

1. [Contract](src/implementation.rs): `IncrementContract::increment`.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| Instance storage under the key `COUNTER` | The storage field `count: Value<u32>` | Thruput contracts declare their storage as typed fields. |
| `get(&COUNTER).unwrap_or(0)` | `try_get().none_if_missing().unwrap_or(0)` | A missing value still reads as 0. `none_if_missing` throws any error other than a missing value. |
| `log!(&env, ...)` | `debug_log!(...)` | Soroban logs only in debug builds. `debug_log!` prints in native builds, such as `cargo test`, and compiles to nothing in the guest. |
| `count += 1`, with `overflow-checks = true` | `checked_add(1).unwrap()` | Thruput release builds set `overflow-checks = false`, so `+=` wraps to 0 in the guest. `checked_add` and `unwrap` panic on overflow instead, as `+=` does in Soroban. |
| `set(&COUNTER, &count)` | `set_exclusive(&count)` | Transactions in one block all read the same committed count. With a plain `set`, two calls in one block would both write 1 and the second update would be lost. The exclusive write lets one call change the count in each block and excludes the others. |
| `extend_ttl(50, 100)` | Removed | Thruput storage has no TTL. Data stays until it is deleted. The contract pays the storage deposit, so fund it when you deploy it with `thruput deploy --fund`. |
| One `Env`, three calls | One transaction and one block for each call | Thruput tests call the contract inside a transaction. A transaction must be in a committed block before the next transaction can read its write. |

The overflow check has no test, because the test would need 2³² calls.

To let many calls in one block all land, store the count as a `Balance` and
use `increase`. Concurrent increases then merge. But a call cannot return the
final count, because it does not see the other calls in its block. The
[Thruput counter example](https://github.com/thruputchain/thruput-examples/tree/main/contracts/counter)
uses this pattern.

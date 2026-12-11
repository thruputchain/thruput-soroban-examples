# Errors

The [increment](../increment/README.md) contract, with a limit. `increment`
returns 1 to 5. After that, it throws `Error::LimitReached` and the count stays
at 5.

Source: [soroban-examples/errors](https://github.com/stellar/soroban-examples/tree/53536cf/errors)

## Test and build

```sh
make test
```

Expected: two native tests and two RV32 guest tests pass.

- `test` and `test_rv32`: a caller uses `try_increment`. It gets 1 to 5, and
  then catches `Error::LimitReached`.
- `test_panic` and `test_panic_rv32`: a caller uses `increment` and does not
  catch the error. The sixth and seventh transactions abort with
  `Error::LimitReached`.

To see the log line, run `cargo test -- --nocapture`. Each call prints
`count: <value before the increment>`.

`make build` writes the error declaration to
`target/thruput/errors.spec.json`.

## Read

1. [Contract](src/implementation.rs): `Error` and
   `IncrementContract::increment`.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.

## Differences from the Soroban version

The counter is the same as in the increment port: a `Value<u32>` field and an
exclusive write. Its
[README](../increment/README.md#differences-from-the-soroban-version) gives
the reasons. The count can be at most 5, so `count + 1` cannot overflow and
this port has no overflow check. The error handling is different:

| Soroban | Thruput | Why |
| --- | --- | --- |
| `#[contracterror]`, `#[repr(u32)]`, and derives | `#[contract_exception]` | The macro gives the type its code, derives, and encoding. `throws = Error` on the contract adds the error to the contract spec and the generated bindings. |
| `increment` returns `Result<u32, Error>` | `increment` returns `u32` | Thruput methods do not return errors. They throw them. |
| `Err(Error::LimitReached)` | `throw(Error::LimitReached)` | A throw aborts the call and discards its writes, as an `Err` return does in Soroban. |
| `try_increment()` returns `Ok(Ok(n))` or `Err(Ok(Error::LimitReached))` | `try_increment()` returns `Ok(n)` or `Err(CallError)` | A `CallError` holds the thrown error without decoding it. `try_as::<Error>()` decodes it as the type you name. |
| `#[should_panic(expected = "HostError: Error(Contract, #1)")]` | `assert_abort_as::<Error>()` returns `Error::LimitReached` | An error that no caller catches aborts the whole transaction. The test checks which error the transaction aborted with. |
| `log!` and `env.logs().all()` | `debug_log!`, printed with `--nocapture` | `debug_log!` prints in native builds and compiles to nothing in the guest. |

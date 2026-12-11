# Logging

`hello` logs `Hello <value>` while you develop. It changes no state and
returns nothing.

Source: [soroban-examples/logging](https://github.com/stellar/soroban-examples/tree/53536cf/logging)

## Test and build

```sh
make test
```

Expected: the native test `test` and the RV32 guest test `test_rv32` pass.
Each test calls `hello("Dev")`.

To see the log, run the native test with its output:

```sh
cargo test -- --nocapture
```

Expected: the output contains `Hello Dev`. The guest test prints nothing,
because the guest build has no log.

## Read

1. [Contract](src/implementation.rs): `Contract::hello`.
2. [Checks](tests/common/mod.rs): the shared test. [test.rs](tests/test.rs)
   runs it natively and [test_rv32.rs](tests/test_rv32.rs) runs it in the
   guest.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `hello(env: Env, value: Symbol)` | `hello(value: &str)` | Thruput has no `Symbol` type. A borrowed string reads the argument without a copy. It also accepts text that a `Symbol` refuses, such as spaces or more than 32 characters. |
| `log!(&env, "Hello {}", value)` | `debug_log!("Hello {}", value)` | Both are for development only. `debug_log!` prints with `println!` in native builds, such as `cargo test`, and compiles to nothing in the guest. |
| A Wasm built with the `release-with-logs` profile logs on a network | No guest build logs | You cannot deploy a contract whose logs you can see. Use events for anything that an application must read. |
| `log!` records a diagnostic event, which tests and RPC simulation return | `debug_log!` writes plain text to stdout | A Thruput test cannot read the log, so the test checks only that the call succeeds. Simulation returns no logs. |
| No attribute | `#[cfg_attr(target_arch = "riscv32", allow(unused_variables))]` on `hello` | In the guest, `debug_log!` drops its arguments, so `value` is unused. The scaffold denies warnings, so the guest build would fail without the attribute. |
| `env.register_at` a fixed address | `deploy_contract` with a nonce | The Soroban test fixes the address only because the expected log line contains it. |

The SDK also has `log(&[u8])`, the `ConsoleLog` syscall. It runs in the guest,
but a node does not print it, and the test executor prints it only when
`SDK_TEST_ENABLE_SYSCALL_LOGGING=1` is set.

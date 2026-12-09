# Logging

`hello` writes `Hello <value>` to the log. It changes no state and returns
nothing.

Source: [soroban-examples/logging](https://github.com/stellar/soroban-examples/tree/main/logging)

## Test and build

```sh
make test
```

Expected: the native test `test` and the RV32 guest test `test_rv32` pass.
Each test calls `hello("Dev")`.

To see the log, turn on syscall logging in the test executor:

```sh
SDK_TEST_ENABLE_SYSCALL_LOGGING=1 cargo test 2>&1 | grep ConsoleLog
SDK_TEST_ENABLE_SYSCALL_LOGGING=1 thruput test 2>&1 | grep ConsoleLog
```

Expected: each command prints a line that ends with `ConsoleLog: Hello Dev`.
The executor prints every syscall at the trace level, so `grep` keeps only
the log line.

## Read

1. [Contract](src/implementation.rs): `Contract::hello`.
2. [Checks](tests/common/mod.rs): the shared test. [test.rs](tests/test.rs)
   runs it natively and [test_rv32.rs](tests/test_rv32.rs) runs it in the
   guest.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `hello(env: Env, value: Symbol)` | `hello(value: &str)` | Thruput has no `Symbol` type. A borrowed string reads the argument without a copy. It also accepts text that a `Symbol` refuses, such as spaces or more than 32 characters. |
| `log!(&env, "Hello {}", value)` | `log(format!("Hello {value}").as_bytes())` | The `log` syscall takes bytes, so the contract formats the message itself. `format!` needs `alloc`, which the guest `thruput-sdk` dependency enables. |
| `log!` compiles to nothing in release builds, unless you build with the `release-with-logs` profile | `log` is in every build | The guest build makes the call. The test executor prints it only when `SDK_TEST_ENABLE_SYSCALL_LOGGING` is set. On a network, the log is not visible to applications. |
| `env.logs().all()` returns the log lines, and the test compares them | The test checks only that the call succeeds | A Thruput test cannot read the log. Use the commands above to see it. |
| `env.register_at` a fixed address | `deploy_contract` with a nonce | The Soroban test fixes the address only because the expected log line contains it. The Thruput log line has no address. |

To log only while you develop, use `debug_log!` instead. It prints in native
builds, such as `cargo test`, and compiles to nothing in the guest. The
[increment](../increment/README.md) port uses it.

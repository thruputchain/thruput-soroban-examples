# Other Custom Types

A catalogue of the types that a contract can take and return. Most methods
return their argument unchanged. The contract also has an odd-number check, a
method that names its caller in an event, and a counter.

Source: [soroban-examples/other_custom_types](https://github.com/stellar/soroban-examples/tree/53536cf/other_custom_types)

## Test and build

```sh
make test
```

Expected: five native tests and five RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test` | `u32_fail_on_even(1)` returns 1. This is the Soroban test. |
| `test_even` | `u32_fail_on_even(2)` throws `Error::NumberMustBeOdd`. |
| `test_round_trip` | Every type method returns its argument, so each type encodes and decodes. |
| `test_auth` | `auth` returns its caller and emits `AuthEvent` with the caller as the `hello` topic, for two callers. |
| `test_count` | `inc` returns 1 and then 2, and `get_count` returns 2. |

`make build` writes every method, type, error, and event to
`target/thruput/other_custom_types.spec.json`.

## Read

1. [Contract](src/implementation.rs): the types, then the methods.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.

## Type mapping

| Soroban | Thruput | Notes |
| --- | --- | --- |
| `Symbol` | `Symbol`, an alias for `heapless::String<32>` | A bounded string. The spec records it as `string`, without the limit. Thruput has no `Symbol` type and does not need one: Soroban uses symbols for storage keys, event topics, and method names, and Thruput uses typed storage fields, event signatures, and hashed entrypoint IDs. |
| `String` | `alloc::string::String` | Allowed as a method argument and result. A `#[contract_type]` field must be bounded, so `Test.c` uses `Symbol`. |
| `Bytes` | `Vec<u8>` | The spec records it as `vec<u8>`. |
| `BytesN<9>` | `[u8; 9]` | |
| `Vec<u32>` | `alloc::vec::Vec<u32>` | |
| `Map<u32, bool>` | `Vec<(u32, bool)>` | Thruput has no map value type for arguments, results, or custom types. A list of pairs does not keep keys unique or sorted. For keyed data in contract storage, use `storage::Map`. |
| `(Symbol, u32)`, `Option<u32>` | The same Rust types | |
| `U256`, `I256` | `U256`, `I256` from the SDK | |
| `Address` | `ContractAddress` | |
| `Val` | Not ported | Thruput has no value of any type. The `val` method is left out. |
| `#[contracttype]` struct, tuple struct, and enums | `#[contract_type]` | Each enum variant needs an explicit discriminant, so `SimpleEnum` numbers its variants and `ComplexEnum` numbers its cases. |
| `ComplexEnum3::Some((Address, i128))`, a variant that holds a tuple | `ComplexEnum3::Some(ContractAddress, i128)`, a variant with two fields | A tuple can be a method argument or result, but not a `#[contract_type]` field or variant: the SDK does not implement `MintableType` for tuples. Two fields hold the same data. |
| `ComplexStruct`, with a `Vec<ComplexEnum2>` field | The same, with `alloc::vec::Vec` | |

## Other differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `fn name(env: Env, ...)` on every method | No `Env`. Methods without state take no `self`. | `get_count` and `inc` use storage, so they take `&self` and `&mut self`. |
| `auth(addr, world)`, with `addr.require_auth()` | `auth(world)`, with `get_caller()` as the address | In Thruput, the caller is the address that authorizes the call, so the method needs no address argument and no check. A call through another contract names that contract, and another account cannot submit the call for the user. |
| `#[contractevent(topics = ["auth"])]` | `#[derive(Event)]` | Topic 0 is the event signature, which replaces the static `"auth"` topic. `hello` is topic 1, and `world` is the payload. |
| `Result<u32, Error>` from `u32_fail_on_even` | `throw(Error::NumberMustBeOdd)` | Thruput methods throw errors. |
| Persistent storage under `COUNTER`, and `count += 1` | `count: Value<u32>`, `checked_add(1).unwrap()`, and an exclusive write | As in the [increment port](../increment/README.md#differences-from-the-soroban-version). |
| `RoyalCard` with `#[repr(u32)]` and "TODO" comments | `RoyalCard` with explicit values and no comments | The Soroban comments are an exercise for a tutorial. |

The new tests cover what the single Soroban test does not: every type in the
guest, the error, `auth`, and the counter.

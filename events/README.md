# Events

The [increment](../increment/README.md) contract, with an event. Each call to
`increment` emits an `IncrementEvent` with the new count as its payload.

Source: [soroban-examples/events](https://github.com/stellar/soroban-examples/tree/53536cf/events)

## Test and build

```sh
make test
```

Expected: the native test `test` and the RV32 guest test `test_rv32` pass.
Three calls return 1, 2, and 3. Each call emits one `IncrementEvent` from the
contract, with the count as its payload.

`make build` writes the event declaration to
`target/thruput/events.spec.json`, with its signature, topics, and payload
fields.

## Read

1. [Contract](src/implementation.rs): `IncrementEvent` and
   `IncrementContract::increment`.
2. [Checks](tests/common/mod.rs): the shared test. [test.rs](tests/test.rs)
   runs it natively and [test_rv32.rs](tests/test_rv32.rs) runs it in the
   guest.

## Differences from the Soroban version

The counter is the same as in the increment port: a `Value<u32>` field, a
`checked_add(1).unwrap()`, and an exclusive write. Its
[README](../increment/README.md#differences-from-the-soroban-version) gives
the reasons. The event is different:

| Soroban | Thruput | Why |
| --- | --- | --- |
| `#[contractevent(topics = ["COUNTER", "increment"])]` | `#[derive(Event)]` with no topic fields | Thruput has no static topics. Topic 0 is the event signature, which the SDK makes from the package name, the package version, and the type name. The signature identifies the event, so it replaces the two static topics. Applications read the signature from the contract spec. |
| `data_format = "single-value"`: the payload is the bare count | The payload is the struct's non-topic fields, here only `count` | Thruput has no data format option. A consumer decodes the payload with the event's spec and reads `count`. |
| `IncrementEvent { count }.publish(&env)` | `log_event(&IncrementEvent { count })`, and `emits(IncrementEvent)` on the contract | `emits` adds the event to the contract spec and the generated bindings. Emitting alone does not. |
| `env.events().all()` returns the events of the last call, compared as typed events (`IncrementEvent { count }.to_xdr(..)`), filtered with `filter_by_contract`, or built as tuples | Each `env.transact` returns a `TransactResult` with that transaction's events. `filter_events::<IncrementEvent>(&address)` returns the typed events from the contract | The test checks the event count, the signature topic, and the typed payload, and which contract emitted the event. |

The signature changes when the package name, the package version, or the type
name changes. Consumers that filter on a stored signature must update it.

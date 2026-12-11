# TTL

Soroban's example shows how to extend the time to live (TTL) of contract data,
and how to test it. Thruput storage has no TTL, so this example has no code.
It shows what replaces TTL on Thruput.

Source: [soroban-examples/ttl](https://github.com/stellar/soroban-examples/tree/53536cf/ttl)

## The Thruput way

On Soroban, each entry lives for a number of ledgers. Temporary data is
deleted when its TTL ends, and persistent and instance data is archived. A
contract or any caller extends the TTL, and pays rent to do it.

On Thruput, data stays until a contract deletes it. Storage is paid for with a
refundable deposit, not rent:

- When a contract writes new data, the runtime locks native tokens from the
  contract's balance, by the storage type and size.
- When the contract deletes the data, the runtime returns the deposit to the
  contract.
- If the contract cannot fund a write, the transaction is excluded from the
  block.

So the work that TTL does on Soroban moves to two places:

| Need | Soroban | Thruput |
| --- | --- | --- |
| Keep data alive | Extend the TTL of each entry, and pay rent | Fund the contract with native tokens: `thruput deploy --fund`, or `thruput transfer <contract> <amount>`. `thruput deploy --estimate` shows the storage funding before you deploy. |
| Data that expires | Temporary storage, deleted when its TTL ends | Store an explicit deadline, check it on read, and delete the entry when it is no longer needed, to get the deposit back. |

The [timelock](../timelock/README.md) port uses a deadline: it stores a
`TimePoint` and checks it against the block's time. The
[atomic_swap](../atomic_swap/README.md) port deletes used orders.

See [Compute, Capacity & Storage](https://www.thruput.network/docs/architecture/storage-economics/)
and the [Coming from Stellar](https://www.thruput.network/docs/architecture/coming-from/stellar/)
guide.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| Persistent, instance, and temporary storage | One kind of storage, with typed handles such as `Value`, `Map`, and `Balance` | Thruput has one persistent model. A handle's type sets its merge rules and deposit, not its lifetime. |
| `extend_ttl(threshold, extend_to)` for each kind of storage | No call | Data does not expire. |
| Methods call `extend_ttl` to keep their data alive, as Soroban's increment example does on each call | The ports remove these calls, as the [increment](../increment/README.md) port does | The contract's funding keeps data alive. The [timelock](../timelock/README.md) and [atomic_swap](../atomic_swap/README.md) ports say to deploy with `--fund`. |
| Tests set `min_persistent_entry_ttl`, `max_entry_ttl`, and the ledger sequence, and read `get_ttl` | No test: there is no contract code | The tests use `TestEnvironment::no_cost()`, which turns storage costs off. |

# Auth

A counter for each user. `increment(value)` adds `value` to the caller's own
counter and returns the new count. Only a user can change that user's counter.

Source: [soroban-examples/auth](https://github.com/stellar/soroban-examples/tree/53536cf/auth)

## Test and build

```sh
make test
```

Expected: two native tests and two RV32 guest tests pass.

- `test` and `test_rv32`: the Soroban test's calls. `user_1` adds 5, 2, and
  3, and gets 5, 7, and 10. `user_2` adds 1 and 4, and gets 1 and 5.
- `test_same_block` and `test_same_block_rv32`: two users can increment in
  the same block. A second increment by the same user in that block is
  excluded.

## Read

1. [Contract](src/implementation.rs): `IncrementContract::increment`.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.

## How authorization differs

In Soroban, `increment(user, value)` takes the user as an argument and calls
`user.require_auth()`. The host then checks that the user signed an
authorization for this exact call: this contract, this method, and these
arguments. That authorization can come from a relayer's transaction, and it
can cover a tree of nested calls.

In Thruput, the caller is the user. `get_caller()` returns the address that
called the method directly, and transaction admission has already checked the
signature of the account that sent the transaction. A method that changes only
the caller's own state needs no user argument and no check. This is how native
Thruput code is written, for example ERC20 `transfer`.

This changes three things:

- No one can submit the call for the user, as a Soroban relayer or fee sponsor
  can. Thruput does not support sponsored transactions yet.
- A call through another contract changes that contract's counter, not the
  user's, because the other contract is the caller.
- Authorization covers the whole transaction, not one call with its arguments.
  To grant authority for one operation, use an auth token (`Signed<T>`).

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `increment(env, user: Address, value: u32)` | `increment(&mut self, value: u32)` | The user is the caller. See [How authorization differs](#how-authorization-differs). |
| `user.require_auth()` | `let user = get_caller()` | |
| Persistent storage under `DataKey::Counter(user)` | `counters: Map<ContractAddress, Value<u32>>` | Each key of a Thruput `Map` is a separate storage location, so different users never conflict. `test_same_block` shows this. |
| `count += value` | `checked_add(value).unwrap()` | Thruput release builds wrap on overflow. `checked_add` and `unwrap` panic instead, as `+=` does in Soroban. |
| `set(&key, &count)` | `at_mut_exclusive(&user).set(&count)` | One increment for each user in each block, so no increment is lost. As in the [increment port](../increment/README.md#differences-from-the-soroban-version), but for each key. |
| The test checks `env.auths()`: the user authorized `increment(user, 5)` | The test calls as each user and checks each user's counter | Thruput has no authorization tree to inspect. |

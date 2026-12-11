# Timelock

A simplified claimable balance, like Stellar's. A depositor puts an amount of
a token in the contract and names up to 10 claimants and a time bound. One
claimant can then claim the whole amount:

- with a `Before` bound, at or before the bound's timepoint;
- with an `After` bound, at or after it. This is the timelock.

The contract takes one deposit only. The tests use the
[token port](../token/README.md) as the token.

Source: [soroban-examples/timelock](https://github.com/stellar/soroban-examples/tree/53536cf/timelock)

## Test and build

```sh
make test
```

`make build` builds the token first, because the guest tests load its
artifact. Expected: eight native tests and eight RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test_deposit_and_claim` | The Soroban test: deposit 800, then a claimant claims it. |
| `test_double_deposit_not_possible` | The Soroban test: a second deposit throws `Error::AlreadyInitialized`. |
| `test_unauthorized_claim_not_possible` | The Soroban test: a caller who is not a claimant gets `Error::NotClaimant`. |
| `test_out_of_time_bound_claim_not_possible` | The Soroban test: a claim before an `After` bound throws `Error::TimePredicateNotFulfilled`. |
| `test_double_claim_not_possible` | The Soroban test: a second claim throws `Error::NothingToClaim`. |
| `test_deposit_after_claim_not_possible` | The Soroban test: a deposit after the claim throws `Error::AlreadyInitialized`. |
| `test_deposit_needs_the_callers_allowance` | Another caller cannot deposit the depositor's tokens, even when the depositor gave the contract an allowance. |
| `test_one_claim_per_block` | Two claims in one block both see the deposit, but only one lands, even when the contract holds enough tokens for both. |

## Read

1. [Contract](src/implementation.rs): the types, the storage, then `deposit`
   and `claim`.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.

## Differences from the Soroban version

### Interface and authorization

| Soroban | Thruput | Why |
| --- | --- | --- |
| `deposit(from, token, amount, claimants, time_bound)` with `from.require_auth()` | `deposit(token, amount, claimants, time_bound)`, by the caller as depositor | The caller is the depositor, so the caller authorizes the arguments, as `require_auth` does. Another caller cannot deposit for the depositor. |
| `deposit` calls `token.transfer(from, contract, amount)`, which the depositor's authorization covers | The depositor calls `adjust_allowance(timelock, amount)` and then `deposit`, in one transaction. `deposit` calls `transfer_from(caller, timelock, amount)` | The contract is the token's caller, so it can move the depositor's tokens only with an allowance. `deposit` spends all of it in the same transaction, so no allowance is left. `test_deposit_needs_the_callers_allowance` shows that only the depositor can spend it. |
| `claim(claimant)` with `claimant.require_auth()` | `claim()`, by the caller as claimant | The caller is the claimant. |
| `panic!` with a message | `Error::TooManyClaimants`, `AlreadyInitialized`, `NotClaimant`, `TimePredicateNotFulfilled`, and `NothingToClaim` | A guest panic has no message, so a typed error keeps the tests meaningful. A second claim panics in Soroban with no message. Here it throws `NothingToClaim`. |
| The tests check `env.auths()` after each call | Each call is made by the address that Soroban's test checks | Thruput has no authorization tree. See the [auth port](../auth/README.md#how-authorization-differs). |

An allowance is a budget, not authority for one call. A narrower option is a
one-time grant, a `Signed<T>` auth token that authorizes exactly one spend.
It needs a token that accepts grants, such as `ERC20Permit`. Later ports in
this repository use grants.

### Behavior and storage

| Soroban | Thruput | Why |
| --- | --- | --- |
| `TimeBound { kind, timestamp: u64 }`, compared with the ledger timestamp in seconds | `TimeBound { kind, timepoint: TimePoint }`, compared with `get_block_timepoint()` | A `TimePoint` is the block's time. It is stored and compared as one, so the contract needs no integer for time. |
| The test sets the ledger timestamp to 12345 | The tests fix the block timepoint with `advance_block_at`, and bounds are one second after it | Blocks move only forward in time, so the tests start a little after the current block. |
| `claimants` is a `soroban_sdk::Vec` | `claimants` is an `alloc::vec::Vec`, with the `alloc` feature on the guest SDK | Thruput uses Rust's types. |
| Instance storage for the flag and the balance. `claim` removes the balance | `Value` fields. `claim` deletes the balance with `delete_exclusive`, and `deposit` writes with `set_exclusive` | Transactions in one block read the same snapshot, so two claims both see the deposit. The exclusive delete lets only one of them land. With a plain `delete`, both land and the contract pays twice when it holds enough tokens. `test_one_claim_per_block` shows this. |

As in Soroban, `deposit` accepts an empty claimant list, and a `Before` bound
that has already passed. Nobody can claim such a deposit, and the contract
has no refund. The [fuzzing](../fuzzing/README.md) example adds the claimant
check, as Soroban's fuzzing example does.

On a network, the contract pays the storage deposits for its entries, so
deploy it with `thruput deploy --fund`. The tests use
`TestEnvironment::no_cost()`, which turns storage costs off.

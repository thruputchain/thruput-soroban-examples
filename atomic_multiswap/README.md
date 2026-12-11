# Atomic multiswap

Matches a batch of swap orders between parties that give token A and parties
that give token B, with a simple price check. Each match is a swap through
the [atomic_swap](../atomic_swap/README.md) contract.

The parties do not need to know each other, or that this contract uses their
orders. Each party signs its order for the swap contract, which verifies it.
This contract only matches orders and submits them, as any matcher could.

The tests use the [token port](../token/README.md) for both tokens. Read
[atomic_swap](../atomic_swap/README.md) first.

Source: [soroban-examples/atomic_multiswap](https://github.com/stellar/soroban-examples/tree/53536cf/atomic_multiswap)

## Test and build

```sh
make test
```

`make build` builds the token and the swap contract first, because the guest
tests load their artifacts. Expected: three native tests and three RV32 guest
tests pass.

| Test | What it checks |
| --- | --- |
| `test_atomic_multi_swap` | The Soroban test: a0 swaps with b1, and a1 with b2. a2 and b0 match no one, and their balances do not change. |
| `test_multi_swap_with_duplicate_account` | The Soroban test: one party gives token A in two orders, and another gives token B in two. |
| `test_failed_swap_skipped` | A matching swap that the swap contract refuses is skipped, and the rest of the batch settles. Its orders stay unused, and fill in a later call. |

## Read

1. [Contract](src/implementation.rs): `SwapSpec`, then `multi_swap`.
2. [Checks](tests/common/mod.rs): `spec` signs an order off chain.
   [test.rs](tests/test.rs) runs the checks natively and
   [test_rv32.rs](tests/test_rv32.rs) runs them in the guest.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `SwapSpec { address, amount, min_recv }`, and each party authorizes the swap contract's `swap` with those terms | `SwapSpec { order, signature }`: the party's signed `SwapOrder` for the swap contract. The order names the party | The signed order is the party's authorization. See [atomic_swap](../atomic_swap/README.md#differences-from-the-soroban-version). |
| `multi_swap(swap_contract, token_a, token_b, swaps_a, swaps_b)` | `multi_swap(swap_contract, swaps_a, swaps_b)` | Each order names its tokens, and the swap contract checks that they match. |
| `contractimport!` of the swap contract's Wasm | A path dependency on the `atomic-swap` crate, and its generated `AtomicSwapContractClient` | As in [cross_contract](../cross_contract/README.md). `make build` builds the swap contract first, because the guest tests load its artifact. |
| `swap_client.try_swap(..)` | `swap.try_swap(..)` on the generated client | The generated client has a `try_` form of each method, which returns the failure instead of aborting. A failed swap's writes are rolled back, including the orders it recorded as used. |
| `swaps_a`, `swaps_b` as Soroban `Vec`s | `alloc::vec::Vec<SwapSpec>`, with the `alloc` feature on the guest SDK | Thruput uses Rust's types. |
| The tests check which parties authorized a swap with `env.auths()` | The tests check that the unmatched parties' balances do not change | Thruput has no authorization tree. |

`SwapSpec::order` copies a signed order for each swap attempt, because
`Operation` does not implement `Clone`.

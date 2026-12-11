# Atomic swap

An atomic token swap between two parties who do not need to know each other.
Each party signs an order for only its own side, off chain: the token it
gives, the token it gets, the most it gives, and the least it accepts. Anyone
who finds two matching orders can submit the swap. Both transfers happen, or
neither does.

The tests use the [token port](../token/README.md) for both tokens.
[atomic_multiswap](../atomic_multiswap/README.md) matches many orders in one
call with this contract.

Source: [soroban-examples/atomic_swap](https://github.com/stellar/soroban-examples/tree/53536cf/atomic_swap)

## How a swap works

1. **Setup, once for each party:** in one transaction, the party gives the
   swap contract an allowance on the token it gives, and calls
   `register_key(key)` with the Ed25519 key that signs its orders. The caller
   is the party, so the key is bound to the party's address.
2. **Order, off chain:** the party signs a `SwapOrder` as a signed operation
   (`SignedOp`). The signature covers the network, the swap contract, the
   order's type and fields, and a nonce with an expiry block. In an app, the
   party's wallet signs it with `signOperation`.
3. **Swap:** a matcher submits `swap(a, order_a, signature_a, b, order_b,
   signature_b)`. The contract checks each order against the key its party
   registered, with the `thruput-signed-op` crate, and records it as used.
   It checks that the orders match, then moves each token straight from one
   party to the other with `transfer_from`.

## Test and build

```sh
make test
```

`make build` builds the token first, because the guest tests load its
artifact. Expected: nine native tests and nine RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test_atomic_swap` | The Soroban test: a matcher swaps the two orders, and each party gets the least it accepts. |
| `test_another_key` | An order signed by another key than the party's throws `SignedOpError::InvalidSignature`. |
| `test_unregistered_party` | A party with no registered key throws `Error::KeyNotRegistered`. |
| `test_unmatched_orders` | Too little of token B throws `Error::NotEnoughTokenB`, and orders for other tokens throw `Error::TokensDoNotMatch`. |
| `test_order_fills_once` | A signed order submitted again throws `SignedOpError::AlreadyConsumed`. |
| `test_same_block_swaps` | One order in two swaps in one block fills once, even with allowance and balance for both. Swaps of different orders in one block both land. |
| `test_prune` | Anyone can delete a used order's record after its expiry block, and no one can before. |
| `test_nonces_are_per_party` | Two attackers with no tokens swap nothing for nothing, with the nonce of a pending order. The pending order still fills, and two parties can use the same nonce. |
| `test_order_for_another_party` | When one key is registered for two addresses, an order for one address does not fill from the other: `Error::WrongParty`. |

## Read

1. [Contract](src/implementation.rs): `SwapOrder`, the key registry and the
   replay cache, then `swap`.
2. [Checks](tests/common/mod.rs): `sign` is what a wallet does off chain.
   [test.rs](tests/test.rs) runs the checks natively and
   [test_rv32.rs](tests/test_rv32.rs) runs them in the guest.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `a.require_auth_for_args((token_a, token_b, amount_a, min_b_for_a))`, and the same for `b` | Each party signs a `SwapOrder { party, give_token, get_token, give_amount, min_get }` as a signed operation, and `swap` verifies it | A Thruput call has one caller, and here neither party is the submitter. A signed operation is Thruput's off-chain authorization: a contract verifies it against a key from its own state. The order has the same fields that Soroban's authorization covers, so an order can fill either side. |
| No setup: a party's authorization also covers its token transfer | Once for each party: an allowance for the swap contract, and `register_key` | An ordinary Thruput account cannot authorize a token transfer with an off-chain signature. The swap contract moves tokens with the allowance, and checks orders against the registered key. This is the 0x and Permit2 model on EVM. |
| `swap(a, b, token_a, token_b, amount_a, min_b_for_a, amount_b, min_a_for_b)` | `swap(a, order_a, signature_a, b, order_b, signature_b)` | The signed orders carry the tokens and amounts, so the call does not repeat them. `swap` checks that the tokens match, which Soroban's argument order did. |
| Soroban's authorization is single-use by the host | The contract embeds one `SignedOpReplayCache` for each party, and each order has a nonce and an expiry block | The replay cache records each used order under an exclusive lock, so an order fills once, also within a block. |
| The host scopes each authorization to its address | The order names its party, and each party has its own replay cache | A signature proves a key, not an address, so the order must say whose tokens it moves. One shared cache would let any address use a party's nonce first and so cancel its order. `test_nonces_are_per_party` shows this. |
| Each side moves the full amount to the contract, then the minimum to the other party, then refunds the rest | Each side moves the minimum straight to the other party with `transfer_from` | Soroban routes through the contract so that a party's signature does not name the other party. A Thruput order does not name it either, so one transfer is enough. The result is the same. |
| `panic!` with a message | `Error::NotEnoughTokenB`, `NotEnoughTokenA`, `KeyNotRegistered`, `TokensDoNotMatch`, and the crate's `SignedOpError` | A guest panic has no message, so a typed error keeps the tests meaningful. |
| The test checks `env.auths()` for both parties | A matcher submits the swap, and each party's signed order is its authorization | Thruput has no authorization tree. |

Swaps that use different orders do not conflict, so many swaps can land in
one block. Each swap writes only the two orders' replay entries and the
balances it moves.

On a network, the contract pays the storage deposits for registered keys and
used orders, so deploy it with `thruput deploy --fund`. Anyone can call
`prune` to delete an expired order's record and free its storage. The tests use `TestEnvironment::no_cost()`,
which turns storage costs off.

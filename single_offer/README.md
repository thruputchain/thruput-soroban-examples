# Single offer

Trading of one token pair between one seller and many buyers. The seller
creates an offer with a price, puts the sell token in the contract, and can
change the price or withdraw. A buyer trades the buy token for the sell token
at the offer's price.

The tests use the [token port](../token/README.md) for both tokens.

Source: [soroban-examples/single_offer](https://github.com/stellar/soroban-examples/tree/53536cf/single_offer)

## Test and build

```sh
make test
```

`make build` builds the token first, because the guest tests load its
artifact. Expected: five native tests and five RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test` | The Soroban test: create, deposit, a refused trade under the buyer's minimum, a trade, a withdrawal, a price update, and a second trade. |
| `test_seller_and_prices` | Only the seller can withdraw or update the price, the offer is created once, and a price cannot be zero. |
| `test_same_block_trades` | Trades by two buyers in one block both land. When together they take more than the offer holds, the runtime excludes the one that would overdraw. |
| `test_price_update_applies_next_block` | A trade in the same block as a price update gets the old price. The new price applies from the next block. |
| `test_trade_overflow` | A trade whose sell amount does not fit in an `i128` throws `Error::Overflow`. |

## Read

1. [Contract](src/implementation.rs): how to use it, the `Offer` type, then
   the methods.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.

## Differences from the Soroban version

### Interface and authorization

| Soroban | Thruput | Why |
| --- | --- | --- |
| `create(seller, sell_token, buy_token, sell_price, buy_price)` with `seller.require_auth()` | `create(sell_token, buy_token, sell_price, buy_price)`, by the caller as seller | The caller is the seller. Deploy and create in one transaction, so that no one else can create the offer first. |
| `trade(buyer, buy_token_amount, min_sell_token_amount)` with `buyer.require_auth()`, which also covers the buyer's `transfer` to the contract | `trade(buy_token_amount, min_sell_token_amount)`, by the caller as buyer. The buyer calls `adjust_allowance(offer, buy_token_amount)` and then `trade`, in one transaction | The contract is the token's caller, so it can move the buyer's tokens only with an allowance. `trade` spends all of it in the same transaction, so no allowance is left. |
| `trade` moves the buy token from the buyer to the contract, then from the contract to the seller | `trade` moves it from the buyer to the seller with one `transfer_from` | Soroban sends it through the contract so that the buyer's signed payload names the contract, not a third party. A Thruput allowance names the contract either way, so the second transfer is not needed. |
| `withdraw` and `updt_price` with `offer.seller.require_auth()` | `ensure(get_caller() == offer.seller, Error::NotSeller)` | The Thruput caller check, with a new error. |
| `updt_price` | `update_price` | Soroban's short symbols allow at most 9 characters. Thruput method names have no such limit. |
| `panic!` with a message, and a panic on overflow | `Error::AlreadyCreated`, `ZeroPrice`, `PriceTooLow`, `NotSeller`, and `Overflow` | A guest panic has no message, so a typed error keeps the tests meaningful. |
| The tests check `env.auths()` after each call | Each call is made by the address that Soroban's test checks | Thruput has no authorization tree. See the [auth port](../auth/README.md#how-authorization-differs). |

### Behavior and storage

| Soroban | Thruput | Why |
| --- | --- | --- |
| Instance storage for the offer | A `Value<Offer>`. `create` and `update_price` write it with `set_exclusive`. `trade` only reads it | Trades by many buyers in one block merge, because no trade writes the offer. The token's checked debit of the offer's sell balance excludes a trade that would overdraw. `test_same_block_trades` shows this. |
| Ledgers run transactions one after another, so a price update applies to the next transaction | A trade in the same block as a price update gets the old price | Transactions in a block read the block's snapshot. An exclusive write does not stop reads of the old value. The buyer's minimum is the protection, as in Soroban. `test_price_update_applies_next_block` shows this. |
| `buy_token_amount.checked_mul(sell_price).unwrap_optimized() / buy_price` | `checked_mul_div_i128(buy_token_amount, sell_price, buy_price).or_throw(Error::Overflow)` | Release guest builds do not check overflow, so the check must stay explicit. The SDK's checked `a * b / d` has a 256-bit intermediate, so a large product does not fail when the result fits. |

On a network, the contract pays the storage deposit for its offer, so deploy
it with `thruput deploy --fund`. The tests use `TestEnvironment::no_cost()`,
which turns storage costs off.

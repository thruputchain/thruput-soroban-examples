# Liquidity pool

A constant-product automated market maker (AMM) with a 0.3% swap fee, for one
pair of tokens:

- A depositor adds both tokens at the pool's ratio and gets pool shares.
- Anyone can swap one token for the other.
- A share owner withdraws their part of both tokens.

The tests use the [token port](../token/README.md) for both tokens.

Source: [soroban-examples/liquidity_pool](https://github.com/stellar/soroban-examples/tree/53536cf/liquidity_pool)

## Test and build

```sh
make test
```

`make build` builds the token first, because the guest tests load its
artifact. Expected: eight native tests and eight RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test` | The Soroban test: deposit, swap, and withdraw everything. No allowance is left after the swap. |
| `deposit_amount_zero_should_panic` | The Soroban test: a deposit with a zero amount throws `Error::AmountsNotPositive`. |
| `swap_reserve_one_nonzero_other_zero` | The Soroban test: a token sent straight to an empty pool does not make a swap possible. |
| `test_withdraw_needs_shares` | A caller can withdraw only their own shares. |
| `test_one_pool_change_per_block` | Two swaps in one block are each valid alone, but only one lands. The next block prices against the new reserves. |
| `test_invariant_overflow` | With large, unequal reserves, the product in the swap's invariant check does not fit in 256 bits. The swap throws `Error::Overflow`. With a plain `*`, the guest swap would succeed on wrapped products. |
| `test_deposit_for_no_shares` | A deposit that is too small for one share throws `Error::NoSharesMinted` and moves no tokens. |
| `test_large_amounts` | A first deposit whose `balance_a * balance_b` does not fit in an `i128` gets exact shares. A swap on that pool throws `Error::Overflow`. |

## Read

1. [Contract](src/implementation.rs): the storage, then `deposit`, `swap`,
   and `withdraw`, with checked math.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.

## Differences from the Soroban version

### Interface and authorization

| Soroban | Thruput | Why |
| --- | --- | --- |
| `deposit(to, ..)`, `swap(to, ..)`, and `withdraw(to, ..)` with `to.require_auth()` | `deposit(..)`, `swap(..)`, and `withdraw(..)`, by the caller | The caller is the depositor, the swapper, or the share owner. |
| The depositor's authorization covers the pool's `transfer` calls | The caller gives the pool allowances, calls the method, and deletes what is left of the allowances, in one transaction | The pool is the token's caller, so it can move the caller's tokens only with an allowance. `deposit` and `swap` may spend less than the allowance, so the transaction deletes the rest. The tests' `deposit` and `submit_swap` helpers show this. |
| `__constructor(token_a, token_b)` | `initialize(token_a, token_b)`. A second call throws `Error::AlreadyInitialized` | Deploy and initialize in one transaction (`thruput deploy --init initialize`). |
| `get_rsrvs` | `get_reserves` | Soroban's short symbols allow at most 9 characters. Thruput method names have no such limit. |
| `panic!` with a message, and a panic on overflow | Typed errors, such as `Error::InAmountOverMax`, `Error::InsufficientShares`, and `Error::Overflow` | A guest panic has no message, so a typed error keeps the tests meaningful. |
| `swap` with `out` equal to the whole reserve divides by zero | `Error::NotEnoughToBuy` | The pool cannot sell its whole reserve. |
| The tests check `env.auths()` after each call | Each call is made by the address that Soroban's test checks | Thruput has no authorization tree. See the [auth port](../auth/README.md#how-authorization-differs). |
| `contractmeta!` adds a description to the Wasm | Not ported | A Thruput contract spec has no free-form metadata. |

### Behavior and storage

| Soroban | Thruput | Why |
| --- | --- | --- |
| Reserves and total shares in separate instance entries | One `Value<Pool>` with both reserves and the total shares, written with `set_exclusive` | Each deposit, swap, and withdrawal prices against the reserves at the start of the block. The exclusive write lets only one of them land in each block. With a plain `set`, two swaps in one block both land: each pays out against the same reserves, and one pool write replaces the other, so the pool's books no longer match its tokens. `test_one_pool_change_per_block` shows this. |
| Soroban runs transactions one after another, so many swaps can use one pool in a ledger, each at the price that the one before left | One deposit, swap, or withdrawal per pool in each block | A constant-product price depends on every trade before it, so trades on one pool cannot merge. This port keeps the simple design. thruput-examples shows two ways to scale: [swap](https://github.com/thruputchain/thruput-examples/tree/main/contracts/swap) queues swaps in an `RCQ`, whose inserts do not conflict, and then runs them one after another in one transaction. [speedex](https://github.com/thruputchain/thruput-examples/tree/main/contracts/speedex) is a batch auction that prices all orders in a batch together. |
| `deposit`, `swap`, and `withdraw` read the pool's token balances from the token contracts | The pool computes its balances from its reserves and the amounts that it moves | The pool knows every amount it moves, so it needs no call to the tokens. Tokens sent straight to the pool stay there, and the pool does not count them. In Soroban, the next deposit, swap, or withdrawal counts them. |
| Shares in persistent entries, read, changed, and written | `Map<ContractAddress, Balance>`. A deposit credits shares lazily, and a withdrawal debits them with a checked decrease | The `Balance` pattern from the token port. A missing entry reads as zero. |
| `*`, `/`, `+`, and `-`, which panic on overflow | The SDK's `checked_mul_div_i128` for each `a * b / d`, `checked_*` with `.or_throw(Error::Overflow)` for the rest, and `U256` and `I256` for the first deposit's square root and the swap's invariant | Release guest builds do not check overflow, so plain `*` wraps in the guest while native tests still panic. `checked_mul_div_i128` uses a 256-bit intermediate, so a large product does not fail when the result fits, where Soroban's `i128` math panics. `test_large_amounts` shows both. |
| `num_integer::Roots::sqrt` | `U256::integer_sqrt` | The product of two `i128` balances needs 256 bits. |
| A deposit that rounds down to no new shares succeeds: the depositor pays and gets nothing | `Error::NoSharesMinted` | The depositor would lose the tokens. This is the one place where the port is stricter than Soroban on purpose. |
| On the first deposit, `min_a` and `min_b` are not checked. Later, only the minimum of the computed amount is checked. A quote of an exact division still adds 1 | The same | The port keeps Soroban's behavior. The desired amounts are used as they are on the first deposit, and the extra unit favors the pool. |

On a network, the pool pays the storage deposits for its state and share
balances, so deploy it with `thruput deploy --fund`. The tests use
`TestEnvironment::no_cost()`, which turns storage costs off.

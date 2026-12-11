# Token

A token with an admin, a minter, balances, transfers, expiring allowances,
burns, and metadata. Soroban's example implements the SEP-41 token interface. This port
implements the standard Thruput token interfaces instead, so wallets, other
contracts, and the SDK's `thruput-sep41` adapter work with it:

| Interface | Crate | Methods |
| --- | --- | --- |
| `ERC20` | `thruput-erc20-if` | `initialize`, `transfer`, `transfer_from`, `adjust_allowance`, `delete_allowance`, `delete_balance`, `allowance`, `get_balance_of`, `get_balance`, `mint`, `total_supply` |
| `ERC20AllowanceExpiry` | `thruput-erc20-if` | `reset_allowance` |
| `ERC20Burn` | `thruput-erc20-controls-if` | `burn`, `burn_from` |
| `ERC20Metadata` | `thruput-erc20-metadata-if` | `initialize`, `name`, `symbol`, `decimals` |
| `ERC20Admin` | `thruput-erc20-controls-if` | `initialize`, `admin`, `set_admin`, `minter`, `set_minter`, `policy` |

`ERC20Admin` is the standard admin interface for tokens that follow Stellar
issuer policy. This token supports only the open policy: no holder
authorization and no clawback, as in the Soroban example.

Source: [soroban-examples/token](https://github.com/stellar/soroban-examples/tree/53536cf/token)

## Test and build

```sh
make test
```

Expected: ten native tests and ten RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test` | The Soroban test: mint, approve, transfer, transfer from, change the admin, and approve again. |
| `test_admin_and_minter` | The initializer sets a separate admin and minter. Only the minter can mint, and only the admin can change either role. After `set_admin`, the minter stays the same until the new admin calls `set_minter`. |
| `test_open_policy_only` | Initializing with a policy that requires holder authorization throws `ERC20ControlsError::InvalidPolicy`. |
| `test_burn` | The Soroban test: burn from an allowance, then burn directly. Each burn also lowers the total supply. |
| `transfer_insufficient_balance` | The Soroban test: the transfer throws `ERC20Error::TooLarge`. |
| `transfer_from_insufficient_allowance` | The Soroban test: the transfer throws `ERC20Error::TooLarge`. |
| `decimal_is_over_eighteen` | The Soroban test: initializing with 19 decimals throws `TokenError::DecimalsTooLarge`. |
| `test_zero_allowance` | The Soroban test: `transfer_from` with a zero amount needs no allowance. |
| `test_allowance_expires` | An allowance reads zero, and cannot be spent, after its expiry block. |
| `test_erc20_conformance` | The SDK's ERC20 conformance suite (`thruput-erc20-native-test`): every `ERC20` operation and event, checked against a model. |

## Read

1. [Contract](src/implementation.rs): the storage, the helpers, then one
   `#[contract] impl` for each interface.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.
3. thruput-examples'
   [ERC20](https://github.com/thruputchain/thruput-examples/tree/main/contracts/erc20)
   is the documented reference token. This port follows its storage and
   balance patterns, and adds allowance expiry.

## Differences from the Soroban version

### Interface and authorization

| Soroban (SEP-41) | Thruput | Why |
| --- | --- | --- |
| `transfer(from, to, amount)` with `from.require_auth()` | `transfer(receiver, amount)`, from the caller | The caller is the owner. The same holds for `burn(amount)`. |
| `transfer_from(spender, from, to, amount)` with `spender.require_auth()` | `transfer_from(owner, receiver, amount)`, by the caller as spender | The caller is the spender. The same holds for `burn_from(owner, amount)`. |
| `approve(from, spender, amount, live_until_ledger)`: an absolute, expiring allowance | `reset_allowance(spender, until)` then `adjust_allowance(spender, amount)`, in one transaction. For zero, `delete_allowance(spender)` | Thruput allowances change by signed differences, which merge with concurrent spending. `reset_allowance` sets the allowance to zero with an expiry, under an exclusive lock that covers the following `adjust_allowance`. `delete_allowance` removes the allowance and frees its storage. The tests' `approve` helper shows both. |
| `live_until_ledger`, a ledger number | `until`, a block height, inclusive | Thruput measures time in blocks. |
| `approve` panics if the expiration is in the past and the amount is positive | `reset_allowance` accepts any block | The allowance is then expired at once. |
| `allowance(from, spender)` and `balance(id)` | `allowance(owner, spender)` and `get_balance_of(addr)` | The `ERC20` names. `get_balance` returns the caller's balance. |
| `name()`, `symbol()`, `decimals()` return values | They return `Option` | `ERC20Metadata` allows a token without metadata. |
| `transfer` takes a `MuxedAddress` | `transfer` takes a `ContractAddress` | Thruput has no muxed addresses. |
| One admin, which mints and calls `set_admin`, with `admin.require_auth()` | Two roles from `ERC20Admin`: the minter calls `mint`, and the admin calls `set_admin` and `set_minter` | A caller who is not the minter gets `ERC20Error::MustBeContractOwner`. A caller who is not the admin gets `ERC20ControlsError::Unauthorized`. `set_admin` does not change the minter, so in Soroban `set_admin` also moves the right to mint, and here the new admin calls `set_minter`. `test_admin_and_minter` shows this. |
| The tests check `env.auths()` after each call | Each call is made by the address that Soroban's test checks | Thruput has no authorization tree to inspect. See the [auth port](../auth/README.md#how-authorization-differs). |

### Behavior and storage

| Soroban | Thruput | Why |
| --- | --- | --- |
| `__constructor(admin, decimal, name, symbol)` | `ERC20Admin::initialize(minter, name, symbol, decimals, policy)`, called by the admin | The caller becomes the admin. Deploy and initialize in one transaction, so no one else can initialize first. `ERC20::initialize(admin)` and `ERC20Metadata::initialize(admin, ..)` also work, because each interface defines an initializer. They make the admin the minter too. A second call throws `ERC20Error::AlreadyInitialized`. |
| `panic!("Decimal must not be greater than 18")` | `TokenError::DecimalsTooLarge` | A guest panic has no message, so a typed error keeps the test meaningful. No interface declares it, so `#[contract_type_spec(export)]` adds it to the spec. |
| `panic!("insufficient balance")` and `panic!("insufficient allowance")` | `ERC20Error::TooLarge` | The standard error. |
| A negative amount panics | `ERC20Error::NegativeAmount` | The standard error, from `check_amount`. |
| Balances read, changed, and written as `i128` | `Map<ContractAddress, Balance>`: a checked debit, and a lazy credit that merges with other transactions | Transfers to the same receiver can land in one block. thruput-examples' ERC20 shows this in `tests/same_block.rs`. |
| No total supply | `total_supply`, which `ERC20` requires | `mint` checks the supply first, which bounds every balance. |
| Temporary storage for allowances | A `Node` with a `Balance` amount and an optional expiry, deleted by `delete_allowance` or `reset_allowance` | Thruput has no temporary storage. A `Balance` skips a change of zero, so a zero `transfer_from` creates no allowance entry, as `test_zero_allowance` checks in Soroban. An `NNInt` would write one. |
| `extend_ttl` on every call | Removed | Thruput has no TTL. |
| No delete methods | `delete_allowance` and `delete_balance` | `ERC20` requires them. They free storage. |
| SEP-41 events: `Mint`, `Transfer`, `Approve`, `Burn`, and a custom `SetAdmin` | `MintEvent`, `TransferEvent`, `AllowanceResetEvent` with `AllowanceChangeEvent`, `BurnEvent`, `SetAdminEvent`, and `SetMinterEvent` | The interfaces' events. Reset then change is Soroban's `Approve`. `SetAdminEvent` is standard here. |
| The test-only `get_allowance` returns `Option` | Not ported | `test_zero_allowance` checks the behavior instead of the storage entry. |

On a network, the token contract pays the storage deposits for balances and
allowances, so deploy it with `thruput deploy --fund`. The tests use
`TestEnvironment::no_cost()`, which turns storage costs off.

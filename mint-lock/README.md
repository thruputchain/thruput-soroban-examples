# Mint lock

A contract that lets an admin give other addresses a limited right to mint a
token. The contract is the token's minter. The admin sets a limit and an
epoch length, in blocks, for each minter. A minter can mint up to its limit in
each epoch. The admin can always mint.

The tests use the [token port](../token/README.md) as the token.

Source: [soroban-examples/mint-lock](https://github.com/stellar/soroban-examples/tree/53536cf/mint-lock)

## Test and build

```sh
make test
```

`make build` builds the token first, because the guest tests load its
artifact. Expected: four native tests and four RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test` | The Soroban test: the admin mints without a limit, and a minter mints within its limit. `minter` reports the usage. |
| `test_disallow_negative` | The Soroban test: neither the admin nor a minter can mint a negative amount. |
| `test_roles_and_limits` | Only the admin can change the admin or a minter, and only a configured minter can mint. A minter cannot go over its limit, a new limit keeps the epoch's usage, and the next epoch has the full limit again. |
| `test_same_block_mints` | Mints by one minter in one block merge when the limit covers them. When they do not, the runtime excludes the one that goes over. This also holds for the first mints of an epoch. |

## Read

1. [Contract](src/implementation.rs): the storage, then the methods. `mint`
   holds the lesson of this port.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.

## Differences from the Soroban version

### Interface and authorization

| Soroban | Thruput | Why |
| --- | --- | --- |
| `mint(contract, minter, to, amount)` with `minter.require_auth_for_args(..)` | `mint(contract, to, amount)`, by the caller as minter | The caller is the minter. |
| `set_admin` and `set_minter` with `admin.require_auth()` | `ensure(get_caller() == admin, Error::NotAuthorized)` | The Thruput caller check, with a new error code, 4. |
| `__constructor(admin)` | `initialize(admin)`. A second call throws `Error::AlreadyInitialized`, a new error code, 5 | Deploy and initialize in one transaction (`thruput deploy --init initialize`). |
| A `MintInterface` trait, which declares a client for any `mint(to, amount)` | `ERC20Client` from `thruput-erc20-if` | `mint` is part of the standard token interface. |
| The test makes the contract the admin of a Stellar Asset Contract | The admin initializes the token with the contract as its minter, through `ERC20Admin::initialize` | The token port has a separate minter role. The contract's `mint` passes the token's minter check because the contract is the caller. |
| `minter` returns `Result<(MinterConfig, u32, MinterStats), Error>` | `minter` returns `(MinterConfig, u64, MinterStats)` and throws `Error::NotAuthorizedMinter` | A Thruput method throws its error. The epoch is a `u64`, because a block height is 64 bits. |
| The tests check `mock_auths` for each call | Each call is made by the address that Soroban's test authorizes | Thruput has no authorization tree. See the [auth port](../auth/README.md#how-authorization-differs). |

### Behavior and storage

| Soroban | Thruput | Why |
| --- | --- | --- |
| Usage in temporary storage: one entry for each contract, minter, epoch length, and epoch, which expires at the end of the epoch | One storage node for each minter: its config, the epoch of its usage, and the part of the limit that is left. The first mint of a new epoch resets it to the full limit. | Thruput has no temporary storage. With one node for each minter, old epochs do not build up. |
| `mint` reads the used amount, adds to it, checks it against the limit, and writes it | `mint` spends the part of the limit that is left, with a checked decrease of an `NNInt` | This is how a token spends a balance. Mints by one minter in one block merge, and the runtime excludes a mint that would take the total over the limit. With a read and a write, the mints conflict, and a minter can mint only once in each block. `test_same_block_mints` shows this. |
| `set_minter` keeps the epoch's usage unless the epoch length changes, because usage is stored by epoch length | The same | If the epoch length changes and then changes back in one epoch, Soroban finds the old usage again. This port starts again from zero. |
| The test sets the ledger number to put the minter in epoch 150 | The tests read the epoch from the block height | The test environment advances one block at a time. |
| The test checks the usage entry's TTL | Not ported | Thruput has no TTL. |
| `test_disallow_negative` mints to a token that does nothing | The test mints to the token port | One token for all tests. |

On a network, the contract pays the storage deposits for its minter entries,
so deploy it with `thruput deploy --fund`. The tests use
`TestEnvironment::no_cost()`, which turns storage costs off.

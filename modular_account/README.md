# Modular account

An account that verifies no signature of its own. It delegates
authentication to other addresses: its registered signers. A signer can be
any address, such as a key's account or another account contract, and it
authenticates itself in its own way. The account acts when a signer calls it.

The tests use the [token port](../token/README.md) as a contract for the
account to call. Read [simple_account](../simple_account/README.md) first.

Source: [soroban-examples/modular_account](https://github.com/stellar/soroban-examples/tree/53536cf/modular_account)

## Test and build

```sh
make test
```

`make build` builds the token first, because the guest tests load its
artifact. Expected: three native tests and three RV32 guest tests pass.

| Test | What it checks |
| --- | --- |
| `test` | The Soroban test: a registered signer acts for the account. The token sees the account as its caller and moves the account's tokens. The token's own error passes through. |
| `test_unknown_delegate_is_rejected` | The Soroban test: another address gets `Error::UnknownDelegate`. |
| `test_empty_delegates_is_rejected` | The Soroban test: an account with no signer is refused with `Error::InsufficientDelegates`. The signers are registered only once. |

## Read

1. [Contract](src/implementation.rs): `initialize` registers the signers, and
   `invoke` checks the caller and acts for the account.
2. [Checks](tests/common/mod.rs): the shared tests. [test.rs](tests/test.rs)
   runs them natively and [test_rv32.rs](tests/test_rv32.rs) runs them in the
   guest.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `__check_auth` reads the delegates that the user attached to the authorization entry (`get_delegated_signers`), and forwards the authorization to each with `delegate_auth` | `invoke` checks that its caller is a registered signer: `get_caller()` | A Thruput address authenticates itself before it calls: the node admitted its transaction, or its contract code ran. So the caller's identity is the delegated authentication, and nothing is forwarded. |
| The account authorizes calls that other contracts check with `require_auth` | `invoke(target, entrypoint, gas_limit, calldata)` calls a contract as the account | A Thruput contract sees its caller. For the account to act, its own code makes the call. |
| Several delegates can sign one authorization, and an account could require a threshold | One caller for each call | A Thruput call has one caller. A threshold needs a signer that is itself a multisig, such as [multisig_1_of_n_account](../multisig_1_of_n_account/README.md) or [account](../account/README.md), or approvals collected over several calls. |
| `Error::InsufficientDelegates` when the authorization has no delegates | `Error::InsufficientDelegates` when `initialize` gets no signers | A Thruput call always has a caller. The matching mistake is an account that no one can use. |
| `__constructor(signers)` | `initialize(signers)`, once, with the new `Error::AlreadyInitialized` | Deploy and initialize in one transaction. |
| The test has a `DelegateAccount` contract that records what it approved, and a `Protected` contract that requires the account's authorization | The signer is a plain address, and the token is the protected contract | The token moves the account's tokens only when the account calls it. |

The account has no keys, so it cannot be the source of a transaction. A
signer's transaction calls it.

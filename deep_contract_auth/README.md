# Deep Contract Auth

Contract A calls contract B, and contract B calls contract C. Both B and C
require contract A's authorization. A authorizes the call to B by calling it,
and authorizes the deeper call to C with an auth token that B passes on.

A common real case is a token transfer deep in a call chain: a vault calls a
router, and the router calls the token to move the vault's funds.

Source: [soroban-examples/deep_contract_auth](https://github.com/stellar/soroban-examples/tree/53536cf/deep_contract_auth)

The example is one Cargo workspace with a member crate for each contract:

| Folder | Package | Contents |
| --- | --- | --- |
| [contract_a](contract_a/README.md) | `contract-a` | The authorizer: mints a token for C and calls B |
| [contract_b](contract_b/README.md) | `contract-b` | Checks its caller and passes the token on to C |
| [contract_c](contract_c/README.md) | `contract-c` | Consumes the token and checks its minter. Defines the payload type |

## How the authorization works

1. **A mints a token** with `mint_auth_token`. Only contract C can consume
   it, it is valid through the current block, and the runtime records A as
   its minter. The payload, `AuthorizeFnC`, says what the token allows.
2. **A calls B** with the token as an argument. B requires that its caller is
   the authorizer, which holds because A called B directly.
3. **B calls C** and passes the token as an argument. C's caller is B, so a
   caller check cannot show A's authorization.
4. **C consumes the token.** `consume` fails unless C is the token's consumer,
   and returns the minter. C requires that the minter is the authorizer.

A token travels only as a method argument, so B's and C's signatures show
that they take one. B cannot use the token itself, because only C can consume
it.

## Test and build

From this folder:

```sh
make test
```

`make build` builds the three contracts with `thruput build -p`. All three
artifacts go to the shared `target/thruput/`, where each member's guest tests
load them. `make test` then runs `cargo test --workspace` and
`thruput test --workspace`. Expected: every test passes natively and in the
guest.

| Project | Test | What it checks |
| --- | --- | --- |
| contract_a | `test` | The Soroban test: A calls B, B calls C, and the call succeeds. |
| contract_b | `test_passes_token` | B passes the authorizer's token on to C. |
| contract_b | `test_another_caller` | B refuses a caller who is not the authorizer. |
| contract_c | `test_authorizers_token` | C accepts a token that the authorizer minted. |
| contract_c | `test_another_minters_token` | C refuses a token that someone else minted. |
| contract_c | `test_token_for_another_contract` | C cannot consume a token minted for another contract. |

## Read

1. [Contract C](contract_c/src/implementation.rs): the payload type and the
   minter check.
2. [Contract B](contract_b/src/implementation.rs): the caller check, and the
   token passed on.
3. [Contract A](contract_a/src/implementation.rs): the mint, and the call to B.
4. [Contract A's checks](contract_a/tests/common/mod.rs): deploy all three
   contracts, then call A.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| `env.authorize_as_current_contract(..)` with an entry for C's `authorized_fn_c(A)` | `mint_auth_token(..)` with consumer C and an `AuthorizeFnC` payload | Soroban adds an entry to an authorization tree that any matching `require_auth` deeper in the call can use. A Thruput auth token is a value that the runtime binds to its minter and consumer. |
| The authorization travels beside the calls | The token is an argument of B's and C's methods | Tokens never flow implicitly. A method that does not take a token cannot use one. |
| Soroban binds the authorization to C, the function name, and its arguments | The token binds the consumer (C) and the payload's bytes. C checks the minter | A token for C cannot be used anywhere else. The token does not record the payload's Rust type: the method that receives it chooses the type to decode. C has one such method, so the payload needs no tag. A consumer with two grants that encode the same way must put an operation tag in the payload and check it. |
| B's `authorizer.require_auth()` | `ensure(get_caller() == *authorizer, Error::NotAuthorized)` | A called B directly, so the caller check is enough. This matches Soroban's rule that a contract authorizes its direct calls. |
| C's `authorizer.require_auth()` | `auth.consume()`, then `ensure(minter == *authorizer, Error::NotAuthorized)` | C must check the minter. Any contract can mint a token with this payload, so a token alone proves nothing. Without the check, `test_another_minters_token` fails. |
| The authorization lasts for one invocation | The token is valid through the current block and can be consumed once | `mint_auth_token` takes an expiry block height. |
| Three contracts as modules in one crate, and one test | One Cargo workspace with a crate for each contract, each with its own tests | A Thruput contract is a package: `thruput build` makes one artifact for each package, and a native test registers a whole package. Soroban's single crate builds one Wasm with all three contracts' functions. The workspace shares one toolchain, build configuration, lockfile, and `target`. |

### Notes

- `mint_auth_token` needs the guest SDK's `alloc` feature, so contract A
  turns it on. The minter writes the payload's preimage type,
  `<AuthorizeFnC as MintableType>::Preimage`, not `AuthorizeFnC` itself.
- In a test, the closure that `tx.call(..).run(..)` runs is the caller's own
  frame, so a token minted there has the caller as its minter. The tests use
  this to mint tokens as the authorizer and as Mallory.

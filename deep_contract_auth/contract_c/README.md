# Deep Contract Auth: contract C

The last contract in the chain. `authorized_fn_c(authorizer, auth)` consumes
an auth token and requires that `authorizer` minted it. It also defines the
token's payload type, `AuthorizeFnC`.

Read the example's [README](../README.md) first, and run `make test` in its
folder, which tests all three contracts.

Expected: `test_authorizers_token`, `test_another_minters_token`, and
`test_token_for_another_contract` pass natively and in the guest.

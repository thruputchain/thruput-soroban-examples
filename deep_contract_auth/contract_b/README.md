# Deep Contract Auth: contract B

The middle contract. `authorized_fn_b(authorizer, contract_c, auth)` requires
that `authorizer` is its caller, then passes the authorizer's token on to
contract C.

Read the example's [README](../README.md) first, and run `make test` in its
folder, which tests all three contracts.

Expected: `test_passes_token` and `test_another_caller` pass natively and in
the guest.

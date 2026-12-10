# Deep Contract Auth: contract A

The authorizer. `call_b(contract_b, contract_c)` mints an auth token for
contract C and calls contract B with it.

Read the example's [README](../README.md) first, and run `make test` in its
folder, which tests all three contracts.

Expected: `test` and `test_rv32` pass. Contract A calls B, B calls C, and both
accept A's authorization.

# Deployer: factory

`deploy(code_hash, salt, value)` deploys the
[contract](../contract/README.md) from its code hash and initializes it with
`value`, in one transaction. Only the admin from `initialize` can call it.

Read the example's [README](../README.md) first, and run `make test` in its
folder, which tests both contracts.

Expected: two native tests and two guest tests pass.

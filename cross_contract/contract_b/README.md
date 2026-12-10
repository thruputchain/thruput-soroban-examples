# Cross Contract: contract B

The contract that calls contract A. `add_with(contract, x, y)` calls `add` on
contract A at `contract`, through the generated `ContractAClient`.

Read the example's [README](../README.md) first, and run `make test` in its
folder, which tests both contracts.

Expected: `test` and `test_rv32` pass. Contract B calls contract A, which
returns 12.

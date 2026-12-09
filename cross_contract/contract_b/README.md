# Cross Contract: contract B

The contract that calls contract A. `add_with(contract, x, y)` calls `add` on
contract A at `contract`, through the generated `ContractAClient`.

Read the example's [README](../README.md) first.

```sh
make test
```

`make test` builds contract A first. Expected: `test` and `test_rv32` pass.
Contract B calls contract A, which returns 12.

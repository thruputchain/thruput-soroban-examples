# Workspace: contract B

`ContractB::add_with(contract, x, y)` calls `add` on any contract that
implements `ContractAInterface`, through the generated `ContractAClient`.
Contract B depends only on the interface crate.

Read the example's [README](../README.md) first. From the workspace root,
build contract A before you run contract B's guest test:

```sh
thruput build -p contract-a
thruput test -p contract-b
```

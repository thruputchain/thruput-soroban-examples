# Workspace: contract A

`ContractA` implements `ContractAInterface` from
[contract_a_interface](../contract_a_interface/src/lib.rs). `add(x, y)`
returns `x + y`, and panics when the sum is more than `u32::MAX`.

Read the example's [README](../README.md) first. From the workspace root:

```sh
thruput test -p contract-a
```

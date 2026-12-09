# Cross Contract: contract A

The contract that contract B calls. `add(x, y)` returns `x + y`, and panics
when the sum is more than `u32::MAX`.

Read the example's [README](../README.md) first.

```sh
make test
```

Expected: `test_add` and `test_overflow` pass natively and in the guest.

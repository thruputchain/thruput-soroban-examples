# Cross Contract: contract A

The contract that contract B calls. `add(x, y)` returns `x + y`, and panics
when the sum is more than `u32::MAX`.

Read the example's [README](../README.md) first, and run `make test` in its
folder, which tests both contracts.

Expected: `test_add` and `test_overflow` pass natively and in the guest.

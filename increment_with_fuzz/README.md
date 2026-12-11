# Increment with fuzz

The [increment](../increment/README.md) contract with randomized tests: a
property test that runs with the other tests, and a coverage-guided fuzz
target. Both check one property against random plans of calls and blocks:

- the first increment in a block lands, and returns the next count;
- each later increment in that block is excluded from the block.

Any other result, such as an abort or a fault, fails the property.

The plan decides which calls share a block. On Thruput, that is where
concurrency bugs are: transactions in one block read the same snapshot.

Source: [soroban-examples/increment_with_fuzz](https://github.com/stellar/soroban-examples/tree/53536cf/increment_with_fuzz)

## Test and build

```sh
make test
```

Expected: two native tests and two RV32 guest tests pass, and the fuzz crate
type-checks.

| Test | What it checks |
| --- | --- |
| `test` | The Soroban test: three calls return 1, 2, and 3. |
| `test_counts_up_in_any_block_plan` | The property, for 64 random plans of up to 16 blocks with 0 to 3 calls each. It uses [`proptest`](https://crates.io/crates/proptest), and the guest version runs the compiled contract. Set `PROPTEST_CASES` for more plans. |

## Fuzz

```sh
cargo install cargo-fuzz
make fuzz
```

`make fuzz` runs [`fuzz/fuzz_targets/fuzz_target_1.rs`](fuzz/fuzz_targets/fuzz_target_1.rs)
for 60 seconds (`FUZZ_TIME=600 make fuzz` for longer) with
[`cargo-fuzz`](https://github.com/rust-fuzz/cargo-fuzz) and libFuzzer. It
runs the native contract, about 13 plans a second. A failing input is saved
in `fuzz/artifacts/`.

The project's release profile, in `.cargo/config.toml`, is for the RV32
guest: LTO, stripped symbols, and `panic = "abort"`. A fuzz target is a host program, and with that profile
it fails to link (`undefined symbol: __sancov_gen_`). `make fuzz` sets
`CARGO_PROFILE_RELEASE_LTO=false`, `CARGO_PROFILE_RELEASE_STRIP=false`, and
`CARGO_PROFILE_RELEASE_PANIC=unwind` for the fuzz build.

## What the tests find

Change the contract's exclusive write, `self.count.set_exclusive(&count)`, to
a plain `set`. Then two increments in one block both land, and both return
the same count. `test` still passes, because it makes one call in each block.
The property test fails in both the native and the guest run, and shrinks the
failure to the smallest plan: one block with two calls. The fuzz target finds
it in a few seconds.

proptest saves each failing plan in `tests/*.proptest-regressions`, and runs
those plans first in every later run. The saved plan here is the one from
this deliberate bug.

## Read

1. [Contract](src/implementation.rs): the same as the increment port.
2. [Checks](tests/common/mod.rs): `counts_up_in_any_block_plan` is the
   property. [test.rs](tests/test.rs) and [test_rv32.rs](tests/test_rv32.rs)
   run it with `proptest`.
3. [Fuzz target](fuzz/fuzz_targets/fuzz_target_1.rs): it includes the
   shared checks and runs the same property.

## Differences from the Soroban version

| Soroban | Thruput | Why |
| --- | --- | --- |
| The fuzz target calls `increment` `input.by` times in one test `Env`, and checks that each result is larger | The fuzz input is a plan of blocks, and the target checks the count and the calls that land in each block | In Soroban, calls run one after another. On Thruput, which calls share a block decides which ones land, so the plan is part of the input. |
| `try_increment` results: success, expected error, wrong type, unknown error | `TransactResult::is_success`, and the returned count | A call that is excluded from a block is the expected failure. |
| `soroban-sdk` `testutils::arbitrary` | `libfuzzer-sys` `arbitrary` for plain integers | The Thruput SDK has no `Arbitrary` support for its types. The plan needs only integers. |
| No property test | `proptest`, natively and in the guest | It runs with `make test`, needs no extra tool, and covers the compiled contract. |
| `cargo +nightly fuzz run fuzz_target_1` | `make fuzz` | The project already pins a nightly toolchain. `make fuzz` sets the release profile for a host build. |
| `log!` and `env.logs()` | `debug_log!` | As in the [logging port](../logging/README.md). |
| `extend_ttl` on each call | Removed | Thruput has no TTL. |

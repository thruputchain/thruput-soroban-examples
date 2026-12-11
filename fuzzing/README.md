# Fuzzing

The [timelock](../timelock/README.md) contract, changed a little, with
randomized tests: property tests that run with the other tests, and two
coverage-guided fuzz targets. A depositor puts an amount of a token in the
contract. The claimants can then claim parts of it, before or after a
timepoint, until nothing is left.

The changes from the timelock contract are the same as in Soroban's version:

- `deposit` refuses an amount that is not positive, and an empty claimant
  list.
- `claim(amount)` claims a part of the balance, and refuses more than is
  left. The balance is deleted when nothing is left.

This port also refuses a claim that is not positive. Soroban's version leaves
that to the token, which refuses a negative transfer. Here the contract checks
its own input, so its arithmetic does not depend on the token.

Source: [soroban-examples/fuzzing](https://github.com/stellar/soroban-examples/tree/53536cf/fuzzing)

## Test and build

```sh
make test
```

`make build` builds the [token port](../token/README.md) first, because the
guest tests load its artifact. Expected: five native tests and five RV32 guest
tests pass, and the fuzz crate type-checks.

| Test | What it checks |
| --- | --- |
| `test_claims_in_parts` | A claimant claims 30 and then 70 of a deposit of 100. A claim of more than is left throws `Error::ClaimTooLarge`, a claim of 0 throws `Error::ClaimNotPositive`, a claim by an address that is not a claimant throws `Error::NotClaimant`, and a claim after the last one throws `Error::NothingToClaim`. |
| `test_one_deposit_lands_in_a_block` | Two depositors make the same deposit in one block. Only one lands. |
| `test_one_claim_lands_in_a_block` | Two claimants claim 30 each in one block. Only one lands, though the contract holds enough for both. |
| `test_deposit_then_claim` | Soroban's `proptest.rs`: one deposit and one claim, with any `i128` amounts. |
| `test_steps` | Like Soroban's `fuzz_target_2`: 16 random steps. Each step is a deposit or a claim by one of two addresses, and starts a new block or shares the block with the step before it. Time moves forward by 0 to 255 seconds at each new block. |

The property tests run 64 cases each. Set `PROPTEST_CASES` for more.

## The invariants

The harness keeps a model of the tokens that each address should hold. It
changes the model only when a deposit or a claim lands. When a claim lands,
the harness checks that:

- the caller is a claimant of the deposit;
- the block is inside the time bound.

After each block, it reads the committed state and checks that:

- each address holds what the model says, so no tokens went to the wrong
  address or were paid twice;
- the stored balance is exactly what the contract holds in tokens, and is
  never more than the deposit;
- the stored balance has the claimants of the deposit, and at least one;
- there is no stored balance without a deposit, and no tokens are left
  without a stored balance.

A broken contract fails these checks. If the claimant check or the time-bound
check in `claim` is removed, `test_steps` (native and guest) and
`fuzz_target_2` fail with "a claim by an address that is not a claimant",
"claimed after the bound", or "claimed before the bound".

## Fuzz

```sh
cargo install cargo-fuzz
make fuzz                              # fuzz_target_2 for 60 seconds
make fuzz FUZZ_TARGET=fuzz_target_1    # one deposit and one claim
FUZZ_TIME=600 make fuzz                # longer
```

`make fuzz` runs a target with [`cargo-fuzz`](https://github.com/rust-fuzz/cargo-fuzz)
and libFuzzer on the native contract. A failing input is saved in
`fuzz/artifacts/`.

Fuzzing is slow. One full input of `fuzz_target_2` takes about 0.5 seconds,
and one of `fuzz_target_1` about 0.2 seconds: each input deploys the
contracts in a new test environment, and runs blocks and transactions.
libFuzzer reports a higher rate, because it skips inputs that are shorter
than the input type, without running them.

The fuzz targets and the property tests share the harness in
[tests/common/mod.rs](tests/common/mod.rs): the input types, the steps, and
the invariants. An input type derives [`Arbitrary`](https://crates.io/crates/arbitrary),
which decodes it from bytes. libFuzzer gives the bytes to the fuzz targets,
and `proptest` gives random bytes to the property tests and shrinks them
when a test fails.

The project's release profile, in `.cargo/config.toml`, is for the RV32
guest: LTO, stripped symbols, and `panic = "abort"`. A fuzz target is a host program, and with that profile
it fails to link (`undefined symbol: __sancov_gen_`). `make fuzz` sets
`CARGO_PROFILE_RELEASE_LTO=false`, `CARGO_PROFILE_RELEASE_STRIP=false`, and
`CARGO_PROFILE_RELEASE_PANIC=unwind` for the fuzz build.

## What random inputs find, and what they do not

The shape of the input decides what the tests reach. `Steps` is made so
that valid deposits and claims are likely:

- 16 steps in a fixed array. `arbitrary` decodes a `Vec` with a "continue"
  byte before each element, so random bytes end a `Vec` after one or two
  steps.
- Amounts from 0 to 255, so that a claim often fits the deposit.
  `DepositThenClaim` covers the other `i128` amounts, including negative
  ones.
- One flag for each address that says if it is a claimant.

Random inputs do not find a missing exclusive write. Two plain writes to the
same key in one block conflict if their values differ, so only the first
transaction lands. If the values are the same, both land. Then two equal
deposits, or two equal claims, in one block both land. Random steps almost
never make two equal ones, so `test_one_deposit_lands_in_a_block` and
`test_one_claim_lands_in_a_block` test these cases directly.

## Read

1. [Contract](src/implementation.rs): the timelock contract with the changes
   above.
2. [Harness](tests/common/mod.rs): the input types, `Run`, which submits the
   steps, keeps the model, and checks the invariants, and the tests.
   [test.rs](tests/test.rs) and [test_rv32.rs](tests/test_rv32.rs) run them.
3. Fuzz targets: [fuzz_target_1.rs](fuzz/fuzz_targets/fuzz_target_1.rs) and
   [fuzz_target_2.rs](fuzz/fuzz_targets/fuzz_target_2.rs).

## Differences from the Soroban version

The [timelock port](../timelock/README.md#differences-from-the-soroban-version)
explains the differences in the contract interface and storage. The table
below is about the tests.

| Soroban | Thruput | Why |
| --- | --- | --- |
| `panic!` with a message | `Error::DepositNotPositive`, `NoClaimants`, `ClaimNotPositive`, and `ClaimTooLarge` | A guest panic has no message. |
| Persistent storage instead of instance storage | `Value` fields, as in the timelock port | Thruput has one kind of storage. |
| `assert_invariants` reads the contract's storage directly, with `env.as_contract`, after each call | The contract has two read methods, `initialized` and `claimable_balance`. The harness calls them in a transaction after each block | The invariants are about the committed state, which a block changes as a whole. |
| The invariants check the contract's balance and the tokens it holds | The harness also checks each address's tokens against a model, and checks the caller and the time of each claim that lands | A claim by an address that is not a claimant leaves the contract's own state consistent. Only the addresses' tokens show it. |
| `fuzz_target_2` advances the ledger time and the sequence number at each step | Each step can start a new block at a later timepoint, with `advance_block_at`, or share the block with the step before | On Thruput, which steps share a block decides which ones land. |
| `SorobanArbitrary` generates `Address` values | Inputs pick one of two named addresses by index | The Thruput SDK has no `Arbitrary` support for its types. |
| `proptest-arbitrary-interop` turns an `Arbitrary` type into a `proptest` strategy | `proptest` generates bytes, and the harness decodes them with `arbitrary` | `proptest-arbitrary-interop` 0.1 does not compile with the current `proptest`. |
| The fuzz target uses `env.cost_estimate().budget().reset_unlimited()` | `TestEnvironment::no_cost()` | The tests turn costs off. |
| `cargo +nightly fuzz run fuzz_target_1` | `make fuzz` | The project already pins a nightly toolchain. `make fuzz` sets the release profile for a host build. |

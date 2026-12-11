//! Coverage-guided fuzzing of the increment contract. libFuzzer generates a
//! plan of calls and blocks, and the target checks the same property as
//! `test_counts_up_in_any_block_plan`.
//!
//! Run it with `make fuzz` in the project folder.

#![no_main]

// The target uses only part of the shared checks.
#[allow(dead_code)]
#[path = "../../tests/common/mod.rs"]
mod common;

use increment_with_fuzz::register_mock_contract;
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use thruput_sdk::*;

/// The number of increments submitted in each block.
#[derive(Debug, Arbitrary)]
struct Input {
    blocks: Vec<u8>,
}

fuzz_target!(|input: Input| {
    // The same limits as the property tests.
    let blocks: Vec<u8> = input
        .blocks
        .iter()
        .take(common::MAX_BLOCKS)
        .map(|n| n % (common::MAX_CALLS + 1))
        .collect();

    let env = TestEnvironment::no_cost();
    let hash = *register_mock_contract(&env).as_hash();
    common::counts_up_in_any_block_plan(&env, &hash, &blocks);
});

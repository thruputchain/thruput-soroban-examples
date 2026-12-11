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
    // At most 16 blocks, with 0 to 3 calls each.
    let blocks: Vec<u8> = input.blocks.iter().take(16).map(|n| n % 4).collect();

    let env = TestEnvironment::no_cost();
    let hash = *register_mock_contract(&env).as_hash();
    common::counts_up_in_any_block_plan(&env, &hash, &blocks);
});

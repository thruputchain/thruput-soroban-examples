//! Deposits and claims by two addresses, with time moving forward and
//! steps sharing blocks. The same check as `test_steps`.
//!
//! Run it with `make fuzz FUZZ_TARGET=fuzz_target_2` in the project folder.

#![no_main]

// Each target uses only part of the shared harness.
#[allow(dead_code)]
#[path = "../../tests/common/mod.rs"]
mod common;

use common::{Hashes, Steps};
use libfuzzer_sys::fuzz_target;
use thruput_sdk::*;

fuzz_target!(|input: Steps| {
    let env = TestEnvironment::no_cost();
    let hashes = Hashes {
        timelock: *fuzzing::register_mock_contract(&env).as_hash(),
        token: *token::register_mock_contract(&env).as_hash(),
    };
    common::run_steps(&env, hashes, &input);
});

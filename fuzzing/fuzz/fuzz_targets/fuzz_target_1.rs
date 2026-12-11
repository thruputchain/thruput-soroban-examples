//! One deposit and one claim, with any amounts. The same check as
//! `test_deposit_then_claim`.
//!
//! Run it with `make fuzz FUZZ_TARGET=fuzz_target_1` in the project folder.

#![no_main]

// Each target uses only part of the shared harness.
#[allow(dead_code)]
#[path = "../../tests/common/mod.rs"]
mod common;

use common::{DepositThenClaim, Hashes};
use libfuzzer_sys::fuzz_target;
use thruput_sdk::*;

fuzz_target!(|input: DepositThenClaim| {
    let env = TestEnvironment::no_cost();
    let hashes = Hashes {
        timelock: *fuzzing::register_mock_contract(&env).as_hash(),
        token: *token::register_mock_contract(&env).as_hash(),
    };
    common::deposit_then_claim(&env, hashes, &input);
});

mod common;

use common::Hashes;
use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, Hashes) {
    let env = TestEnvironment::no_cost();
    let hashes = Hashes {
        multiswap: *atomic_multiswap::register_mock_contract(&env).as_hash(),
        swap: *atomic_swap::register_mock_contract(&env).as_hash(),
        token: *token::register_mock_contract(&env).as_hash(),
    };
    (env, hashes)
}

#[test]
fn test_atomic_multi_swap() {
    let (env, hashes) = setup();
    common::multi_swaps(&env, hashes);
}

#[test]
fn test_multi_swap_with_duplicate_account() {
    let (env, hashes) = setup();
    common::multi_swaps_with_duplicate_account(&env, hashes);
}

#[test]
fn test_failed_swap_skipped() {
    let (env, hashes) = setup();
    common::skips_a_failed_swap(&env, hashes);
}

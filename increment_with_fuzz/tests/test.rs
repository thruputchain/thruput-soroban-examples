mod common;

use increment_with_fuzz::register_mock_contract;
use proptest::prelude::*;
use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let hash = *register_mock_contract(&env).as_hash();
    (env, hash)
}

#[test]
fn test() {
    let (env, hash) = setup();
    common::increments(&env, &hash);
}

proptest! {
    // Each case runs in a fresh environment, which takes about 50 ms. Set
    // PROPTEST_CASES for a longer run.
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Random plans: up to `MAX_BLOCKS` blocks, with up to `MAX_CALLS`
    /// increments in each.
    #[test]
    fn test_counts_up_in_any_block_plan(blocks in prop::collection::vec(0..=common::MAX_CALLS, 0..=common::MAX_BLOCKS)) {
        let (env, hash) = setup();
        common::counts_up_in_any_block_plan(&env, &hash, &blocks);
    }
}

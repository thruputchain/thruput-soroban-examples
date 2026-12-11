mod common;

use common::{DepositThenClaim, Hashes, Steps};
use proptest::prelude::*;
use thruput_sdk::*;

fn setup() -> (TestEnvironmentHandle, Hashes) {
    let env = TestEnvironment::no_cost();
    let hashes = Hashes {
        timelock: *fuzzing::register_mock_contract(&env).as_hash(),
        token: *token::register_mock_contract(&env).as_hash(),
    };
    (env, hashes)
}

#[test]
fn test_claims_in_parts() {
    let (env, hashes) = setup();
    common::claims_in_parts(&env, hashes);
}

#[test]
fn test_one_deposit_lands_in_a_block() {
    let (env, hashes) = setup();
    common::one_deposit_lands_in_a_block(&env, hashes);
}

#[test]
fn test_one_claim_lands_in_a_block() {
    let (env, hashes) = setup();
    common::one_claim_lands_in_a_block(&env, hashes);
}

proptest! {
    // Each case runs in a fresh environment. Set PROPTEST_CASES for a longer
    // run.
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// Soroban's `proptest.rs`: one deposit and one claim, with any amounts.
    #[test]
    fn test_deposit_then_claim(bytes in prop::collection::vec(any::<u8>(), 0..64)) {
        let (env, hashes) = setup();
        common::deposit_then_claim(&env, hashes, &common::decode::<DepositThenClaim>(&bytes));
    }

    /// Like Soroban's `fuzz_target_2`: deposits and claims by two addresses,
    /// with time moving forward and steps sharing blocks.
    #[test]
    fn test_steps(bytes in prop::collection::vec(any::<u8>(), 256)) {
        let (env, hashes) = setup();
        common::run_steps(&env, hashes, &common::decode::<Steps>(&bytes));
    }
}

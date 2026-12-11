mod common;

use proptest::prelude::*;
use std::path::PathBuf;
use std::sync::LazyLock;
use thruput_sdk::*;

fn thruput_artifact(file_name: &str) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target"))
        .join("thruput")
        .join(file_name)
}

/// The artifact, loaded once for every case.
static CONTRACT: LazyLock<Contract> =
    LazyLock::new(|| load_rv32_contract(thruput_artifact("increment_with_fuzz.rv32a")));

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let env = TestEnvironment::no_cost();
    let hash = env.setup_create_contract(&CONTRACT);
    (env, hash)
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_rv32() {
    let (env, hash) = setup();
    common::increments(&env, &hash);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// The same random plans, with the compiled contract.
    #[test]
    #[ignore = "requires RV32 build — run via `thruput test`"]
    fn test_counts_up_in_any_block_plan_rv32(blocks in prop::collection::vec(0..=common::MAX_CALLS, 0..=common::MAX_BLOCKS)) {
        let (env, hash) = setup();
        common::counts_up_in_any_block_plan(&env, &hash, &blocks);
    }
}

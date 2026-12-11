mod common;

use common::{DepositThenClaim, Hashes, Steps};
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

/// The token is a separate project, which `make build` builds into its own
/// `target` folder.
fn token_artifact() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../token/target/thruput/token.rv32a")
}

/// The artifacts, loaded once for every case.
static TIMELOCK: LazyLock<Contract> =
    LazyLock::new(|| load_rv32_contract(thruput_artifact("fuzzing.rv32a")));
static TOKEN: LazyLock<Contract> = LazyLock::new(|| load_rv32_contract(token_artifact()));

fn setup() -> (TestEnvironmentHandle, Hashes) {
    let env = TestEnvironment::no_cost();
    let hashes = Hashes {
        timelock: env.setup_create_contract(&TIMELOCK),
        token: env.setup_create_contract(&TOKEN),
    };
    (env, hashes)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_claims_in_parts_rv32() {
    let (env, hashes) = setup();
    common::claims_in_parts(&env, hashes);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_one_deposit_lands_in_a_block_rv32() {
    let (env, hashes) = setup();
    common::one_deposit_lands_in_a_block(&env, hashes);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_one_claim_lands_in_a_block_rv32() {
    let (env, hashes) = setup();
    common::one_claim_lands_in_a_block(&env, hashes);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    #[ignore = "requires RV32 builds of both contracts — run via `make test`"]
    fn test_deposit_then_claim_rv32(bytes in prop::collection::vec(any::<u8>(), 0..64)) {
        let (env, hashes) = setup();
        common::deposit_then_claim(&env, hashes, &common::decode::<DepositThenClaim>(&bytes));
    }

    #[test]
    #[ignore = "requires RV32 builds of both contracts — run via `make test`"]
    fn test_steps_rv32(bytes in prop::collection::vec(any::<u8>(), 256)) {
        let (env, hashes) = setup();
        common::run_steps(&env, hashes, &common::decode::<Steps>(&bytes));
    }
}

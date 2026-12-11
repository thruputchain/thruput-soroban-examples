mod common;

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

/// The guest memory that the contract declares, `initial_memory_bytes` in
/// Cargo.toml. The default test environment accepts only 64 KiB.
const MEMORY_BYTES: u32 = 96 * 1024;

static CONTRACT: LazyLock<Contract> =
    LazyLock::new(|| load_rv32_contract(thruput_artifact("import_ark_bn254.rv32a")));

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let env = TestEnvironment::builder()
        .no_cost()
        .with_max_rv32_memory_bytes(MEMORY_BYTES)
        .build();
    let hash = env.setup_create_contract(&CONTRACT);
    (env, hash)
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_random_points_rv32() {
    let (env, hash) = setup();
    let gas = common::random_points(&env, &hash);
    println!("RV32 mock_verify: {gas} gas");
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_identity_pairs_to_one_rv32() {
    let (env, hash) = setup();
    common::identity_pairs_to_one(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_invalid_point_rv32() {
    let (env, hash) = setup();
    common::invalid_point(&env, &hash);
}

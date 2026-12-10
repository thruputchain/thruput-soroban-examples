mod common;

use common::Hashes;
use std::path::PathBuf;
use thruput_sdk::*;

fn thruput_artifact(file_name: &str) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target"))
        .join("thruput")
        .join(file_name)
}

/// The swap contract and the token are separate projects, which `make build`
/// builds into their own `target` folders.
fn other_artifact(project: &str, file_name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(project)
        .join("target/thruput")
        .join(file_name)
}

fn setup() -> (TestEnvironmentHandle, Hashes) {
    let env = TestEnvironment::no_cost();
    let load = |path| env.setup_create_contract(&load_rv32_contract(path));
    let hashes = Hashes {
        multiswap: load(thruput_artifact("atomic_multiswap.rv32a")),
        swap: load(other_artifact("atomic_swap", "atomic_swap.rv32a")),
        token: load(other_artifact("token", "token.rv32a")),
    };
    (env, hashes)
}

#[test]
#[ignore = "requires RV32 builds of all three contracts — run via `make test`"]
fn test_atomic_multi_swap_rv32() {
    let (env, hashes) = setup();
    common::multi_swaps(&env, hashes);
}

#[test]
#[ignore = "requires RV32 builds of all three contracts — run via `make test`"]
fn test_multi_swap_with_duplicate_account_rv32() {
    let (env, hashes) = setup();
    common::multi_swaps_with_duplicate_account(&env, hashes);
}

#[test]
#[ignore = "requires RV32 builds of all three contracts — run via `make test`"]
fn test_failed_swap_skipped_rv32() {
    let (env, hashes) = setup();
    common::skips_a_failed_swap(&env, hashes);
}

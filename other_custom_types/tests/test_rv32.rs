mod common;

use std::path::PathBuf;
use thruput_sdk::*;

fn thruput_artifact(file_name: &str) -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target"))
        .join("thruput")
        .join(file_name)
}

fn setup() -> (TestEnvironmentHandle, SHA256Hash) {
    let contract = load_rv32_contract(thruput_artifact("other_custom_types.rv32a"));
    let env = TestEnvironment::no_cost();
    let hash = env.setup_create_contract(&contract);
    (env, hash)
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_rv32() {
    let (env, hash) = setup();
    common::returns_odd_number(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_even_rv32() {
    let (env, hash) = setup();
    common::rejects_even_number(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_round_trip_rv32() {
    let (env, hash) = setup();
    common::round_trips_every_type(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_auth_rv32() {
    let (env, hash) = setup();
    common::authorizes_only_the_address(&env, &hash);
}

#[test]
#[ignore = "requires RV32 build — run via `thruput test`"]
fn test_count_rv32() {
    let (env, hash) = setup();
    common::counts(&env, &hash);
}

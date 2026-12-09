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

/// The pause contract is a separate project, which `make build` builds into
/// its own `target` folder.
fn pause_artifact() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../pause/target/thruput/pause.rv32a")
}

/// The compiled increment contract, the native mock pause contract, and the
/// compiled pause contract.
fn setup() -> (
    TestEnvironmentHandle,
    ContractHash<increment_with_pause::IncrementContractClient>,
    ContractHash<increment_with_pause::PauseClient>,
    ContractHash<increment_with_pause::PauseClient>,
) {
    let env = TestEnvironment::no_cost();
    let increment = load_rv32_contract(thruput_artifact("increment_with_pause.rv32a"));
    let increment = ContractHash::new(env.setup_create_contract(&increment));
    let mock = common::register_mock_pause(&env);
    let pause = ContractHash::new(env.setup_create_contract(&load_rv32_contract(pause_artifact())));
    (env, increment, mock, pause)
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_notpaused_rv32() {
    let (env, increment, mock, _) = setup();
    common::increments_when_not_paused(&env, increment, mock);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_paused_rv32() {
    let (env, increment, mock, _) = setup();
    common::throws_when_paused(&env, increment, mock);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_real_rv32() {
    let (env, increment, _, pause) = setup();
    common::follows_the_pause_contract(&env, increment, pause);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_same_block_rv32() {
    let (env, increment, _, pause) = setup();
    common::pause_takes_effect_next_block(&env, increment, pause);
}

#[test]
#[ignore = "requires RV32 builds of both contracts — run via `make test`"]
fn test_initialize_once_rv32() {
    let (env, increment, _, pause) = setup();
    common::initializes_once(&env, increment, pause);
}

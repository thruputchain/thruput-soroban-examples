use increment_with_pause::{Error, IncrementContractClient, Pause, PauseClient};
use thruput_sdk::storage::Value;
use thruput_sdk::*;

static INCREMENT_NONCE: DeployNonce = DeployNonce::new(sha256_static!("INCREMENT_NONCE"));
static PAUSE_NONCE: DeployNonce = DeployNonce::new(sha256_static!("PAUSE_NONCE"));

/// A test-only pause contract, like the Soroban example's mocks. It
/// implements this crate's `Pause` interface and answers with a value that
/// the test sets. One crate cannot hold two implementations of the same
/// interface, so one mock replaces Soroban's two.
#[derive(Debug)]
#[thruput_sdk::storage(domain = "increment-with-pause-test-mock")]
pub struct MockPause {
    answer: Value<bool>,
}

#[contract]
impl Pause for MockPause {
    fn paused(&self) -> bool {
        self.answer.try_get().none_if_missing().unwrap_or(false)
    }
}

#[contract(client = MockPauseClient)]
impl MockPause {
    pub fn set_answer(&mut self, paused: bool) {
        self.answer.set(&paused);
    }
}

/// Registers the mock.
pub fn register_mock_pause(env: &TestEnvironmentHandle) -> ContractHash<PauseClient> {
    ContractHash::of_mock(&env.register_mock(|c| {
        c.register(<MockPause as Pause>::__mock)
            .register(MockPause::__mock);
    }))
}

/// Sets the mock's answer.
fn set_answer(env: &TestEnvironmentHandle, pause: Address<PauseClient>, paused: bool) {
    env.transact(|tx| {
        tx.call(&caller())
            .run(move || MockPauseClient::new(pause.address()).set_answer(paused))
    })
    .assert_success();
    env.advance_block();
}

fn caller() -> ContractAddress {
    ContractAddress::named("caller")
}

/// Deploys the pause contract and the increment contract, and initializes the
/// increment contract, in one transaction. Commits the block.
fn deploy(
    env: &TestEnvironmentHandle,
    increment_hash: ContractHash<IncrementContractClient>,
    pause_hash: ContractHash<PauseClient>,
) -> (Address<IncrementContractClient>, Address<PauseClient>) {
    let result = env.transact(|tx| {
        tx.call(&caller()).run(move || {
            let pause = pause_hash.deploy(&PAUSE_NONCE);
            let increment = increment_hash.deploy(&INCREMENT_NONCE);
            increment.client().initialize(&pause);
            (increment, pause)
        })
    });
    let addresses = result.assert_return_as();
    env.advance_block();
    addresses
}

fn increment(
    env: &TestEnvironmentHandle,
    address: Address<IncrementContractClient>,
) -> TransactResult {
    env.transact(|tx| tx.call(&caller()).run(move || address.client().increment()))
}

/// Sets the real pause contract, with its own client.
fn set_paused(
    env: &TestEnvironmentHandle,
    pause: Address<PauseClient>,
    paused: bool,
) -> TransactResult {
    env.transact(|tx| {
        tx.call(&caller())
            .run(move || pause::PauseClient::new(pause.address()).set(paused))
    })
}

// Both test entry points call these functions with their registered contracts.

/// The Soroban `test_notpaused`: with a mock pause contract that answers
/// "not paused", three increments return 1, 2, and 3.
pub fn increments_when_not_paused(
    env: &TestEnvironmentHandle,
    increment_hash: ContractHash<IncrementContractClient>,
    mock_hash: ContractHash<PauseClient>,
) {
    let (address, mock) = deploy(env, increment_hash, mock_hash);
    set_answer(env, mock, false);

    for expected in 1..=3u32 {
        assert_eq!(increment(env, address).assert_return_as::<u32>(), expected);
        env.advance_block();
    }
}

/// The Soroban `test_paused`: with a mock pause contract that answers
/// "paused", `increment` throws `Error::Paused`.
pub fn throws_when_paused(
    env: &TestEnvironmentHandle,
    increment_hash: ContractHash<IncrementContractClient>,
    mock_hash: ContractHash<PauseClient>,
) {
    let (address, mock) = deploy(env, increment_hash, mock_hash);
    set_answer(env, mock, true);

    assert_eq!(
        increment(env, address).assert_abort_as::<Error>(),
        Error::Paused
    );
}

/// The Soroban `test_real`: the increment contract follows the real pause
/// contract as it is switched off, on, and off again.
pub fn follows_the_pause_contract(
    env: &TestEnvironmentHandle,
    increment_hash: ContractHash<IncrementContractClient>,
    pause_hash: ContractHash<PauseClient>,
) {
    let (address, pause) = deploy(env, increment_hash, pause_hash);

    set_paused(env, pause, false).assert_success();
    env.advance_block();
    assert_eq!(increment(env, address).assert_return_as::<u32>(), 1);
    env.advance_block();

    set_paused(env, pause, true).assert_success();
    env.advance_block();
    assert_eq!(
        increment(env, address).assert_abort_as::<Error>(),
        Error::Paused
    );
    env.advance_block();

    set_paused(env, pause, false).assert_success();
    env.advance_block();
    assert_eq!(increment(env, address).assert_return_as::<u32>(), 2);
}

/// A pause takes effect in the next block. An increment in the same block as
/// `set(true)` reads the committed snapshot, where the contract is not
/// paused, so it succeeds.
pub fn pause_takes_effect_next_block(
    env: &TestEnvironmentHandle,
    increment_hash: ContractHash<IncrementContractClient>,
    pause_hash: ContractHash<PauseClient>,
) {
    let (address, pause) = deploy(env, increment_hash, pause_hash);

    set_paused(env, pause, true).assert_success();
    assert_eq!(increment(env, address).assert_return_as::<u32>(), 1);
    env.advance_block();

    assert_eq!(
        increment(env, address).assert_abort_as::<Error>(),
        Error::Paused
    );
}

/// A second `initialize` throws `Error::AlreadyInitialized`.
pub fn initializes_once(
    env: &TestEnvironmentHandle,
    increment_hash: ContractHash<IncrementContractClient>,
    pause_hash: ContractHash<PauseClient>,
) {
    let (address, pause) = deploy(env, increment_hash, pause_hash);

    let result = env.transact(|tx| {
        tx.call(&caller())
            .run(move || address.client().initialize(&pause))
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::AlreadyInitialized);
}

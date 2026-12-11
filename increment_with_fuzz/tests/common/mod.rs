use increment_with_fuzz::IncrementContractClient;
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("INCREMENT_NONCE");

fn caller() -> ContractAddress {
    ContractAddress::named("caller")
}

/// Deploys the contract and commits the block, so later transactions see it.
fn deploy(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) -> ContractAddress {
    let hash = *contract_hash;
    let address = env
        .transact(|tx| {
            tx.call(&caller())
                .run(move || deploy_contract(&NONCE, &hash))
        })
        .assert_return_as::<ContractAddress>();
    env.advance_block();
    address
}

fn increment(env: &TestEnvironmentHandle, address: ContractAddress) -> TransactResult {
    env.transact(|tx| {
        tx.call(&caller())
            .run(move || IncrementContractClient::new(&address).increment())
    })
}

/// The most blocks in one plan.
pub const MAX_BLOCKS: usize = 16;

/// The most increments submitted in one block.
pub const MAX_CALLS: u8 = 3;

// Both test entry points call these functions with their registered contract.

/// The Soroban test: three calls return 1, 2, and 3.
pub fn increments(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);
    for expected in 1..=3u32 {
        assert_eq!(increment(env, address).assert_return_as::<u32>(), expected);
        env.advance_block();
    }
}

/// The property that the fuzz target and the property tests check, for one
/// plan of blocks: `blocks[i]` is how many increments are submitted in
/// block `i`. However the calls fall into blocks:
///
/// - each increment that lands returns the next count, so the count only
///   goes up, by 1 at a time;
/// - at most one increment lands in each block.
pub fn counts_up_in_any_block_plan(
    env: &TestEnvironmentHandle,
    contract_hash: &SHA256Hash,
    blocks: &[u8],
) {
    let address = deploy(env, contract_hash);
    let mut count = 0;
    for &calls in blocks {
        let mut landed = 0;
        for _ in 0..calls {
            let result = increment(env, address);
            if result.is_success() {
                assert_eq!(result.assert_return_as::<u32>(), count + 1);
                landed += 1;
            }
        }
        assert!(landed <= 1, "{landed} increments landed in one block");
        count += landed;
        env.advance_block();
    }
}

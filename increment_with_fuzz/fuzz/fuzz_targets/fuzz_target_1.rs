//! Coverage-guided fuzzing of the increment contract. libFuzzer generates a
//! plan of calls and blocks, and the target checks that the count only goes
//! up, and that at most one increment lands in a block.
//!
//! Run it with `make fuzz` in the project folder.

#![no_main]

use increment_with_fuzz::{IncrementContractClient, register_mock_contract};
use libfuzzer_sys::arbitrary::{self, Arbitrary};
use libfuzzer_sys::fuzz_target;
use thruput_sdk::*;

static NONCE: SHA256Hash = sha256_static!("INCREMENT_NONCE");

/// The number of increments submitted in each block. Only the low two bits
/// count, so a block has 0 to 3 calls.
#[derive(Debug, Arbitrary)]
struct Input {
    blocks: Vec<u8>,
}

fuzz_target!(|input: Input| {
    let caller = ContractAddress::named("caller");
    let env = TestEnvironment::no_cost();
    let hash = *register_mock_contract(&env).as_hash();
    let address = env
        .transact(|tx| tx.call(&caller).run(move || deploy_contract(&NONCE, &hash)))
        .assert_return_as::<ContractAddress>();
    env.advance_block();

    let mut count = 0u32;
    for calls in input.blocks.iter().take(16).map(|n| n % 4) {
        let mut landed = 0;
        for _ in 0..calls {
            let result = env.transact(|tx| {
                tx.call(&caller)
                    .run(move || IncrementContractClient::new(&address).increment())
            });
            if result.is_success() {
                // The count only goes up, by 1 at a time.
                assert_eq!(result.assert_return_as::<u32>(), count + 1);
                landed += 1;
            }
        }
        // At most one increment lands in a block.
        assert!(landed <= 1, "{landed} increments landed in one block");
        count += landed;
        env.advance_block();
    }
});

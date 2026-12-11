//! The harness that the property tests and the fuzz targets share. The fuzz
//! crate includes this file, so both run the same inputs, steps, and
//! invariants.
//!
//! An input describes what happens: deposits and claims, by which address,
//! with which amounts, and when. Each step also chooses whether it starts a
//! new block. Transactions in one block read the same snapshot, so which
//! steps share a block is part of the input.

use arbitrary::Arbitrary;
use fuzzing::{ClaimableBalance, ClaimableBalanceContractClient, Error, TimeBound, TimeBoundKind};
use std::panic::UnwindSafe;
use thruput_erc20_controls_if::{ERC20AdminClient, Policy};
use thruput_erc20_if::ERC20Client;
use thruput_erc20_metadata_if::{Name, Symbol};
use thruput_sdk::*;

static TIMELOCK_NONCE: SHA256Hash = sha256_static!("TIMELOCK_NONCE");
static TOKEN_NONCE: SHA256Hash = sha256_static!("TOKEN_NONCE");

/// The addresses that deposit and claim.
const NUM_ADDRESSES: usize = 2;

/// The number of steps in one input.
const NUM_STEPS: usize = 16;

/// The contracts' code hashes, from native mocks or RV32 artifacts.
#[derive(Clone, Copy)]
pub struct Hashes {
    pub timelock: SHA256Hash,
    pub token: SHA256Hash,
}

/// The input of `fuzz_target_1` and `test_deposit_then_claim`: one deposit,
/// then one claim, with any amounts.
#[derive(Arbitrary, Clone, Debug)]
pub struct DepositThenClaim {
    pub deposit_amount: i128,
    pub claim_amount: i128,
}

/// The input of `fuzz_target_2` and `test_steps`: a sequence of steps.
///
/// The shape makes valid deposits and claims likely, so that the steps get
/// past the first refusal. A fixed array, because `arbitrary` ends a `Vec`
/// early on random bytes. Amounts are 0 to 255, so that claims often fit
/// the deposit. `DepositThenClaim` covers all other amounts.
#[derive(Arbitrary, Clone, Debug)]
pub struct Steps {
    /// The tokens that each address starts with.
    pub token_mint: u16,
    pub steps: [Step; NUM_STEPS],
}

#[derive(Arbitrary, Clone, Debug)]
pub struct Step {
    /// Whether the step starts a new block. If not, it shares the block
    /// with the step before it.
    pub new_block: bool,
    /// How many seconds the new block is after the one before it.
    pub advance_secs: u8,
    pub command: Command,
}

#[derive(Arbitrary, Clone, Debug)]
pub enum Command {
    Deposit {
        /// An index into the addresses, modulo their number.
        depositor: u8,
        amount: u8,
        /// Whether each address is a claimant.
        claimants: [bool; NUM_ADDRESSES],
        after: bool,
        /// The bound's timepoint, in 8-second units after the first block,
        /// so that the steps often cross it.
        bound_at: u8,
    },
    Claim {
        /// An index into the addresses, modulo their number.
        claimant: u8,
        amount: u8,
    },
}

fn address(index: u8) -> ContractAddress {
    ContractAddress::named(&format!("user{}", index as usize % NUM_ADDRESSES))
}

/// The deposit that landed.
struct Deposit {
    amount: i128,
    claimants: Vec<ContractAddress>,
    time_bound: TimeBound,
}

/// A test run: the environment, the contracts, the time, and a model of what
/// each address should hold. The model changes only when a deposit or claim
/// lands, and the checks compare it with the committed state.
struct Run {
    env: TestEnvironmentHandle,
    timelock: ContractAddress,
    token: ContractAddress,
    /// The timepoint of the open block, in which new transactions run.
    open_time: TimePoint,
    /// The first timepoint, which time bounds count from.
    start: TimePoint,
    deposit: Option<Deposit>,
    /// The tokens that each address should hold.
    expected: [i128; NUM_ADDRESSES],
    /// The balance that the last check saw.
    last_balance: Option<i128>,
}

impl Run {
    /// Deploys the token and the timelock contract, and mints `mints[i]` to
    /// address `i`. Time starts a minute after the current block, because
    /// blocks only move forward in time.
    fn setup(env: &TestEnvironmentHandle, hashes: Hashes, mints: [i128; NUM_ADDRESSES]) -> Self {
        let now = env
            .transact(|tx| {
                tx.call(&ContractAddress::named("reader"))
                    .run(get_block_timepoint)
            })
            .assert_return_as::<TimePoint>();
        let start = now + TimeSpan::from_mins(1);
        env.advance_block_at(start);

        let (timelock, token) = env
            .transact(|tx| {
                tx.call(&ContractAddress::named("token_admin"))
                    .run(move || {
                        let token = deploy_contract(&TOKEN_NONCE, &hashes.token);
                        ERC20AdminClient::new(&token).initialize(
                            &ContractAddress::named("token_admin"),
                            Name::try_from("name").unwrap(),
                            Symbol::try_from("symbol").unwrap(),
                            7,
                            Policy {
                                auth_required: false,
                                auth_revocable: false,
                                clawback_enabled: false,
                            },
                        );
                        for (index, amount) in (0..).zip(mints) {
                            ERC20Client::new(&token).mint(&address(index), amount);
                        }
                        (deploy_contract(&TIMELOCK_NONCE, &hashes.timelock), token)
                    })
            })
            .assert_return_as::<(ContractAddress, ContractAddress)>();
        env.advance_block_at(start);

        Self {
            env: env.clone(),
            timelock,
            token,
            open_time: start,
            start,
            deposit: None,
            expected: mints,
            last_balance: None,
        }
    }

    /// `caller` runs `f` in one transaction, in the open block.
    fn submit<T: WriteXDR>(
        &self,
        caller: ContractAddress,
        f: impl FnOnce() -> T + UnwindSafe,
    ) -> TransactResult {
        self.env.transact(|tx| tx.call(&caller).run(f))
    }

    /// Address `depositor` gives the timelock an allowance and deposits, in
    /// one transaction. A refused deposit is expected: the input chooses any
    /// amounts.
    fn deposit(
        &mut self,
        depositor: u8,
        amount: i128,
        claimants: Vec<ContractAddress>,
        time_bound: TimeBound,
    ) -> TransactResult {
        let (timelock, token) = (self.timelock, self.token);
        let deposit_claimants = claimants.clone();
        let result = self.submit(address(depositor), move || {
            ERC20Client::new(&token).adjust_allowance(&timelock, amount);
            ClaimableBalanceContractClient::new(&timelock).deposit(
                &token,
                amount,
                deposit_claimants,
                time_bound,
            );
        });
        if result.is_success() {
            self.expected[depositor as usize % NUM_ADDRESSES] -= amount;
            // A second deposit must not land. If it does, the check after
            // the block finds tokens that the stored balance does not count.
            self.deposit.get_or_insert(Deposit {
                amount,
                claimants,
                time_bound,
            });
        }
        result
    }

    /// Address `claimant` claims `amount`. A refused claim is expected. A
    /// claim that lands must be by a claimant, inside the time bound.
    fn claim(&mut self, claimant: u8, amount: i128) -> TransactResult {
        let timelock = self.timelock;
        let result = self.submit(address(claimant), move || {
            ClaimableBalanceContractClient::new(&timelock).claim(amount)
        });
        if result.is_success() {
            let deposit = self.deposit.as_ref().expect("a claim without a deposit");
            assert!(
                deposit.claimants.contains(&address(claimant)),
                "a claim by an address that is not a claimant"
            );
            let bound = deposit.time_bound;
            match bound.kind {
                TimeBoundKind::Before => {
                    assert!(self.open_time <= bound.timepoint, "claimed after the bound")
                }
                TimeBoundKind::After => {
                    assert!(
                        self.open_time >= bound.timepoint,
                        "claimed before the bound"
                    )
                }
            }
            self.expected[claimant as usize % NUM_ADDRESSES] += amount;
        }
        result
    }

    /// Commits the open block, opens the next at `next`, and checks the
    /// committed state.
    fn end_block(&mut self, next: TimePoint) {
        self.env.advance_block_at(next);
        self.open_time = next;
        self.check();
    }

    /// Checks the committed state against the model.
    fn check(&mut self) {
        let (timelock, token) = (self.timelock, self.token);
        let (initialized, balance, held, holdings) = self
            .submit(ContractAddress::named("reader"), move || {
                let timelock_client = ClaimableBalanceContractClient::new(&timelock);
                let token_client = ERC20Client::new(&token);
                let holdings: Vec<i128> = (0..NUM_ADDRESSES as u8)
                    .map(|index| token_client.get_balance_of(&address(index)))
                    .collect();
                (
                    timelock_client.initialized(),
                    timelock_client.claimable_balance(),
                    token_client.get_balance_of(&timelock),
                    holdings,
                )
            })
            .assert_return_as::<(bool, Option<ClaimableBalance>, i128, Vec<i128>)>();

        // Each address holds what the landed deposits and claims say, so
        // no tokens went to the wrong address, or were paid twice.
        assert_eq!(holdings, self.expected, "an address holds the wrong amount");

        // There is a balance only after a deposit. Once it is all claimed,
        // there is no balance, but the contract stays initialized.
        assert!(
            initialized || balance.is_none(),
            "a balance without a deposit"
        );
        if let Some(balance) = &balance {
            assert!(balance.amount > 0, "an empty balance is stored");
            // The stored balance is exactly what the contract holds.
            assert_eq!(
                balance.amount, held,
                "the stored balance is not the tokens held"
            );
            let deposit = self.deposit.as_ref().expect("a balance without a deposit");
            assert!(balance.amount <= deposit.amount);
            // The claimants are those of the deposit, and there is at least
            // one. With no claimant, nobody could claim the balance.
            assert!(!balance.claimants.is_empty(), "a balance with no claimant");
            assert_eq!(balance.claimants, deposit.claimants);
        } else {
            assert_eq!(held, 0, "tokens left without a balance");
        }
        self.last_balance = balance.map(|balance| balance.amount);
    }
}

/// One deposit of `deposit_amount` for one claimant, then one claim of
/// `claim_amount`, each in its own block. The depositor has `i128::MAX`
/// tokens, as in Soroban's test. The state is checked after each block.
pub fn deposit_then_claim(env: &TestEnvironmentHandle, hashes: Hashes, input: &DepositThenClaim) {
    let mut run = Run::setup(env, hashes, [i128::MAX, 0]);
    let bound = TimeBound {
        kind: TimeBoundKind::Before,
        timepoint: run.start + TimeSpan::from_hours(1),
    };

    let _ = run.deposit(0, input.deposit_amount, vec![address(1)], bound);
    run.end_block(run.open_time);
    let _ = run.claim(1, input.claim_amount);
    run.end_block(run.open_time);
}

/// A claimant claims a deposit in two parts. Then nothing is left, and a
/// third claim is refused. Soroban's example has no plain test; this one shows
/// the change from the timelock contract.
pub fn claims_in_parts(env: &TestEnvironmentHandle, hashes: Hashes) {
    let mut run = Run::setup(env, hashes, [1000, 0]);
    let bound = TimeBound {
        kind: TimeBoundKind::Before,
        timepoint: run.start + TimeSpan::from_hours(1),
    };

    run.deposit(0, 100, vec![address(1)], bound)
        .assert_success();
    run.end_block(run.open_time);
    run.claim(1, 30).assert_success();
    run.end_block(run.open_time);
    assert_eq!(run.last_balance, Some(70));

    let result = run.claim(1, 71);
    assert_eq!(result.assert_abort_as::<Error>(), Error::ClaimTooLarge);
    let result = run.claim(1, 0);
    assert_eq!(result.assert_abort_as::<Error>(), Error::ClaimNotPositive);
    let result = run.claim(0, 10);
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotClaimant);
    run.claim(1, 70).assert_success();
    run.end_block(run.open_time);
    assert_eq!(run.last_balance, None);
    assert_eq!(run.expected, [900, 100]);

    let result = run.claim(1, 1);
    assert_eq!(result.assert_abort_as::<Error>(), Error::NothingToClaim);
}

/// Two depositors make the same deposit in one block. Only the first lands,
/// so the contract holds one deposit, not two.
pub fn one_deposit_lands_in_a_block(env: &TestEnvironmentHandle, hashes: Hashes) {
    let mut run = Run::setup(env, hashes, [1000, 1000]);
    let bound = TimeBound {
        kind: TimeBoundKind::Before,
        timepoint: run.start + TimeSpan::from_hours(1),
    };

    run.deposit(0, 100, vec![address(0)], bound)
        .assert_success();
    let _ = run.deposit(1, 100, vec![address(0)], bound);
    run.end_block(run.open_time);
    assert_eq!(run.last_balance, Some(100));
}

/// Two claimants claim the same amount in one block. Both read the same
/// balance, and the contract holds enough for both, but only the first claim
/// lands.
pub fn one_claim_lands_in_a_block(env: &TestEnvironmentHandle, hashes: Hashes) {
    let mut run = Run::setup(env, hashes, [1000, 0]);
    let bound = TimeBound {
        kind: TimeBoundKind::Before,
        timepoint: run.start + TimeSpan::from_hours(1),
    };

    run.deposit(0, 100, vec![address(0), address(1)], bound)
        .assert_success();
    run.end_block(run.open_time);
    run.claim(0, 30).assert_success();
    let _ = run.claim(1, 30);
    run.end_block(run.open_time);
    assert_eq!(run.last_balance, Some(70));

    run.claim(1, 70).assert_success();
    run.end_block(run.open_time);
    assert_eq!(run.last_balance, None);
}

/// Runs 16 steps: deposits and claims by two addresses, with time moving
/// forward and blocks starting where the input says. The state is checked
/// after each block.
pub fn run_steps(env: &TestEnvironmentHandle, hashes: Hashes, input: &Steps) {
    let mint = i128::from(input.token_mint);
    let mut run = Run::setup(env, hashes, [mint; NUM_ADDRESSES]);

    for step in &input.steps {
        if step.new_block {
            let next = run.open_time + TimeSpan::from_secs(u64::from(step.advance_secs));
            run.end_block(next);
        }
        match &step.command {
            Command::Deposit {
                depositor,
                amount,
                claimants,
                after,
                bound_at,
            } => {
                let time_bound = TimeBound {
                    kind: if *after {
                        TimeBoundKind::After
                    } else {
                        TimeBoundKind::Before
                    },
                    timepoint: run.start + TimeSpan::from_secs(8 * u64::from(*bound_at)),
                };
                let claimants = (0..)
                    .zip(claimants)
                    .filter(|(_, is_claimant)| **is_claimant)
                    .map(|(index, _)| address(index))
                    .collect();
                let _ = run.deposit(*depositor, i128::from(*amount), claimants, time_bound);
            }
            Command::Claim { claimant, amount } => {
                let _ = run.claim(*claimant, i128::from(*amount));
            }
        }
    }
    run.end_block(run.open_time);
}

/// Decodes an input from random bytes, as `fuzz_target!` does. Too few bytes
/// is not an error: `arbitrary` uses defaults for the rest.
pub fn decode<T: for<'a> Arbitrary<'a>>(bytes: &[u8]) -> T {
    T::arbitrary(&mut arbitrary::Unstructured::new(bytes)).unwrap()
}

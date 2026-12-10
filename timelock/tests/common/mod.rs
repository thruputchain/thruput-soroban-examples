use std::panic::UnwindSafe;
use thruput_erc20_controls_if::{ERC20AdminClient, Policy};
use thruput_erc20_if::{ERC20Client, ERC20Error};
use thruput_erc20_metadata_if::{Name, Symbol};
use thruput_sdk::*;
use timelock::{ClaimableBalanceContractClient, Error, TimeBound, TimeBoundKind};

static TIMELOCK_NONCE: SHA256Hash = sha256_static!("TIMELOCK_NONCE");
static TOKEN_NONCE: SHA256Hash = sha256_static!("TOKEN_NONCE");

fn user(name: &str) -> ContractAddress {
    ContractAddress::named(name)
}

/// Like the Soroban test's `ClaimableBalanceTest`: a token, 1000 tokens for
/// the depositor, and the timelock contract. Every block has the timepoint
/// `now`, as Soroban's test fixes the ledger timestamp at 12345.
struct Test {
    env: TestEnvironmentHandle,
    timelock: ContractAddress,
    token: ContractAddress,
    now: TimePoint,
}

impl Test {
    fn setup(
        env: &TestEnvironmentHandle,
        timelock_hash: SHA256Hash,
        token_hash: SHA256Hash,
    ) -> Self {
        // Blocks move only forward in time, so start a little after the
        // current block.
        let start = env
            .transact(|tx| tx.call(&user("reader")).run(get_block_timepoint))
            .assert_return_as::<TimePoint>();
        let now = start + TimeSpan::from_mins(1);
        env.advance_block_at(now);

        let mut test = Self {
            env: env.clone(),
            timelock: user("unset"),
            token: user("unset"),
            now,
        };
        let depositor = user("depositor");
        let (timelock, token) = test
            .act("token_admin", move || {
                let timelock = deploy_contract(&TIMELOCK_NONCE, &timelock_hash);
                let token = deploy_contract(&TOKEN_NONCE, &token_hash);
                ERC20AdminClient::new(&token).initialize(
                    &user("token_admin"),
                    Name::try_from("name").unwrap(),
                    Symbol::try_from("symbol").unwrap(),
                    7,
                    Policy {
                        auth_required: false,
                        auth_revocable: false,
                        clawback_enabled: false,
                    },
                );
                ERC20Client::new(&token).mint(&depositor, 1000);
                (timelock, token)
            })
            .assert_return_as::<(ContractAddress, ContractAddress)>();
        test.timelock = timelock;
        test.token = token;
        test
    }

    /// `caller` runs `f` in one transaction, in the current block.
    fn submit<T: WriteXDR>(
        &self,
        caller: &str,
        f: impl FnOnce() -> T + UnwindSafe,
    ) -> TransactResult {
        let caller = user(caller);
        self.env.transact(|tx| tx.call(&caller).run(f))
    }

    /// Commits the block. The next block has the same timepoint.
    fn advance_block(&self) {
        self.env.advance_block_at(self.now);
    }

    /// `caller` runs `f` in one transaction, then the block is committed.
    fn act<T: WriteXDR>(&self, caller: &str, f: impl FnOnce() -> T + UnwindSafe) -> TransactResult {
        let result = self.submit(caller, f);
        self.advance_block();
        result
    }

    /// A bound one second away from `now`, like the Soroban test's 12346.
    fn bound(&self, kind: TimeBoundKind) -> TimeBound {
        TimeBound {
            kind,
            timepoint: self.now + TimeSpan::from_secs(1),
        }
    }

    /// `caller` gives the timelock an allowance of `amount` and deposits it,
    /// in one transaction.
    fn deposit(
        &self,
        caller: &str,
        amount: i128,
        claimants: &[&str],
        time_bound: TimeBound,
    ) -> TransactResult {
        let (timelock, token) = (self.timelock, self.token);
        let claimants: Vec<ContractAddress> = claimants.iter().map(|name| user(name)).collect();
        self.act(caller, move || {
            ERC20Client::new(&token).adjust_allowance(&timelock, amount);
            ClaimableBalanceContractClient::new(&timelock)
                .deposit(&token, amount, claimants, time_bound);
        })
    }

    fn submit_claim(&self, claimant: &str) -> TransactResult {
        let timelock = self.timelock;
        self.submit(claimant, move || {
            ClaimableBalanceContractClient::new(&timelock).claim()
        })
    }

    fn claim(&self, claimant: &str) -> TransactResult {
        let result = self.submit_claim(claimant);
        self.advance_block();
        result
    }

    fn balance(&self, owner: ContractAddress) -> i128 {
        let token = self.token;
        self.act("reader", move || {
            ERC20Client::new(&token).get_balance_of(&owner)
        })
        .assert_return_as()
    }
}

// Both test entry points call these functions with their registered contracts.

/// The Soroban `test_deposit_and_claim`. Each call is made by the address
/// that Soroban's test checks with `env.auths()`.
pub fn deposit_and_claim(env: &TestEnvironmentHandle, timelock: SHA256Hash, token: SHA256Hash) {
    let test = Test::setup(env, timelock, token);

    test.deposit(
        "depositor",
        800,
        &["claimant0", "claimant1"],
        test.bound(TimeBoundKind::Before),
    )
    .assert_success();
    assert_eq!(test.balance(user("depositor")), 200);
    assert_eq!(test.balance(test.timelock), 800);
    assert_eq!(test.balance(user("claimant1")), 0);

    test.claim("claimant1").assert_success();
    assert_eq!(test.balance(user("depositor")), 200);
    assert_eq!(test.balance(test.timelock), 0);
    assert_eq!(test.balance(user("claimant1")), 800);
}

/// The Soroban `test_double_deposit_not_possible`.
pub fn refuses_second_deposit(
    env: &TestEnvironmentHandle,
    timelock: SHA256Hash,
    token: SHA256Hash,
) {
    let test = Test::setup(env, timelock, token);
    let bound = test.bound(TimeBoundKind::Before);

    test.deposit("depositor", 1, &["claimant0"], bound)
        .assert_success();
    let result = test.deposit("depositor", 1, &["claimant0"], bound);
    assert_eq!(result.assert_abort_as::<Error>(), Error::AlreadyInitialized);
}

/// The Soroban `test_unauthorized_claim_not_possible`.
pub fn refuses_claim_by_another_caller(
    env: &TestEnvironmentHandle,
    timelock: SHA256Hash,
    token: SHA256Hash,
) {
    let test = Test::setup(env, timelock, token);
    test.deposit(
        "depositor",
        800,
        &["claimant0", "claimant1"],
        test.bound(TimeBoundKind::Before),
    )
    .assert_success();

    let result = test.claim("claimant2");
    assert_eq!(result.assert_abort_as::<Error>(), Error::NotClaimant);
    assert_eq!(test.balance(test.timelock), 800);
}

/// The Soroban `test_out_of_time_bound_claim_not_possible`.
pub fn refuses_claim_outside_time_bound(
    env: &TestEnvironmentHandle,
    timelock: SHA256Hash,
    token: SHA256Hash,
) {
    let test = Test::setup(env, timelock, token);
    test.deposit(
        "depositor",
        800,
        &["claimant0"],
        test.bound(TimeBoundKind::After),
    )
    .assert_success();

    let result = test.claim("claimant0");
    assert_eq!(
        result.assert_abort_as::<Error>(),
        Error::TimePredicateNotFulfilled
    );
}

/// The Soroban `test_double_claim_not_possible`.
pub fn refuses_second_claim(env: &TestEnvironmentHandle, timelock: SHA256Hash, token: SHA256Hash) {
    let test = Test::setup(env, timelock, token);
    test.deposit(
        "depositor",
        800,
        &["claimant0"],
        test.bound(TimeBoundKind::Before),
    )
    .assert_success();

    test.claim("claimant0").assert_success();
    let result = test.claim("claimant0");
    assert_eq!(result.assert_abort_as::<Error>(), Error::NothingToClaim);
    assert_eq!(test.balance(user("claimant0")), 800);
}

/// The Soroban `test_deposit_after_claim_not_possible`.
pub fn refuses_deposit_after_claim(
    env: &TestEnvironmentHandle,
    timelock: SHA256Hash,
    token: SHA256Hash,
) {
    let test = Test::setup(env, timelock, token);
    let bound = test.bound(TimeBoundKind::Before);
    test.deposit("depositor", 800, &["claimant0"], bound)
        .assert_success();
    test.claim("claimant0").assert_success();

    let result = test.deposit("depositor", 200, &["claimant0"], bound);
    assert_eq!(result.assert_abort_as::<Error>(), Error::AlreadyInitialized);
}

/// The depositor's allowance lets only the depositor deposit their tokens.
/// Another caller who calls `deposit` spends their own tokens, so the
/// contract cannot take the depositor's. Soroban's `from.require_auth()`
/// gives the same result.
pub fn deposit_spends_only_the_callers_tokens(
    env: &TestEnvironmentHandle,
    timelock: SHA256Hash,
    token: SHA256Hash,
) {
    let test = Test::setup(env, timelock, token);
    let timelock = test.timelock;
    let token = test.token;
    test.act("depositor", move || {
        ERC20Client::new(&token).adjust_allowance(&timelock, 800)
    })
    .assert_success();

    let bound = test.bound(TimeBoundKind::Before);
    let result = test.act("mallory", move || {
        ClaimableBalanceContractClient::new(&timelock).deposit(
            &token,
            800,
            vec![user("mallory")],
            bound,
        )
    });
    assert_eq!(result.assert_abort_as::<ERC20Error>(), ERC20Error::TooLarge);
    assert_eq!(test.balance(user("depositor")), 1000);
    assert_eq!(test.balance(test.timelock), 0);
}

/// Two claimants who claim in one block both see the deposit, but only one
/// claim lands. The contract holds enough tokens for both, so the exclusive
/// delete stops the second claim, not the token balance.
pub fn one_claim_per_block(env: &TestEnvironmentHandle, timelock: SHA256Hash, token: SHA256Hash) {
    let test = Test::setup(env, timelock, token);
    test.deposit(
        "depositor",
        800,
        &["claimant0", "claimant1"],
        test.bound(TimeBoundKind::Before),
    )
    .assert_success();
    let (timelock, token) = (test.timelock, test.token);
    test.act("token_admin", move || {
        ERC20Client::new(&token).mint(&timelock, 800)
    })
    .assert_success();

    test.submit_claim("claimant0").assert_success();
    test.submit_claim("claimant1")
        .assert_commit_failed_nondeterministically();
    test.advance_block();

    assert_eq!(test.balance(user("claimant0")), 800);
    assert_eq!(test.balance(user("claimant1")), 0);
    assert_eq!(test.balance(test.timelock), 800);
}

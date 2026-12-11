//! Lets an admin give other addresses a limited right to mint a token. This
//! contract is the token's minter. Each minter can mint up to a limit in each
//! epoch, a fixed number of blocks.

use thruput_erc20_if::ERC20Client;
use thruput_sdk::block::get_block_height;
use thruput_sdk::storage::{Map, NNInt, Node, Value};
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    NotAuthorizedMinter = 1,
    DailyLimitInsufficient = 2,
    NegativeAmount = 3,
    NotAuthorized = 4,
    AlreadyInitialized = 5,
}

#[contract_type]
#[cfg_attr(feature = "dev", derive(Debug, PartialEq))]
pub struct MinterConfig {
    pub limit: i128,
    pub epoch_length: u32,
}

#[contract_type]
#[cfg_attr(feature = "dev", derive(Debug, PartialEq))]
pub struct MinterStats {
    pub consumed_limit: i128,
}

/// A minter's config, and its usage in one epoch.
#[thruput_sdk::storage]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct Minter {
    config: Value<MinterConfig>,
    /// The epoch that `remaining` belongs to.
    epoch: Value<u64>,
    /// The part of the limit that is not used in `epoch`. Mints spend it like
    /// a balance, so mints by one minter in one block merge.
    remaining: NNInt,
}

#[thruput_sdk::storage]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct Contract {
    admin: Value<ContractAddress>,
    /// Minters by token, then by minter address.
    minters: Map<ContractAddress, Map<ContractAddress, Node<Minter>>>,
}

/// The current epoch: the block height divided by the epoch length. Every
/// transaction in a block gets the same epoch.
fn current_epoch(config: &MinterConfig) -> u64 {
    get_block_height().cast_unsigned() / u64::from(config.epoch_length)
}

impl Minter {
    fn config(&self) -> MinterConfig {
        self.config
            .try_get()
            .none_if_missing()
            .or_throw(Error::NotAuthorizedMinter)
    }

    /// The amount of `config.limit` used in `epoch`. Zero if the stored usage
    /// is from an earlier epoch.
    fn consumed(&self, config: &MinterConfig, epoch: u64) -> i128 {
        if self.epoch.try_get().none_if_missing() == Some(epoch) {
            config.limit.checked_sub(self.remaining.get()).unwrap()
        } else {
            0
        }
    }
}

impl Contract {
    fn require_admin(&self) {
        ensure(get_caller() == self.admin.get(), Error::NotAuthorized);
    }
}

#[contract(throws = Error)]
impl Contract {
    /// Sets the admin. Deploy and initialize in one transaction
    /// (`thruput deploy --init initialize`). A second call throws.
    pub fn initialize(&mut self, admin: &ContractAddress) {
        ensure(
            self.admin.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );
        self.admin.set_exclusive(admin);
    }

    /// Set the admin.
    pub fn set_admin(&mut self, new_admin: &ContractAddress) {
        self.require_admin();
        self.admin.set_exclusive(new_admin);
    }

    /// Return the admin address.
    #[contract(effect = "readOnly")]
    pub fn admin(&self) -> ContractAddress {
        self.admin.get()
    }

    /// Set the config of a minter for the given token. Only the admin can
    /// call it. Usage in the current epoch stays unless the epoch length
    /// changes, as in Soroban.
    pub fn set_minter(
        &mut self,
        contract: &ContractAddress,
        minter: &ContractAddress,
        config: MinterConfig,
    ) {
        self.require_admin();
        let mut minters = self.minters.at_mut(contract);
        let mut state = minters.at_mut(minter);

        let epoch = current_epoch(&config);
        let consumed = match state.config.try_get().none_if_missing() {
            Some(old) if old.epoch_length == config.epoch_length => state.consumed(&old, epoch),
            _ => 0,
        };
        state.config.set(&config);
        state.epoch.set(&epoch);
        state
            .remaining
            .set(config.limit.checked_sub(consumed).unwrap());
    }

    /// Returns the config, current epoch, and current epoch's stats for a
    /// minter.
    #[contract(effect = "readOnly")]
    pub fn minter(
        &self,
        contract: &ContractAddress,
        minter: &ContractAddress,
    ) -> (MinterConfig, u64, MinterStats) {
        let minters = self.minters.at(contract);
        let state = minters.at(minter);
        let config = state.config();
        let epoch = current_epoch(&config);
        let consumed_limit = state.consumed(&config, epoch);
        (config, epoch, MinterStats { consumed_limit })
    }

    /// Mints `amount` of the `contract` token to `to`. The caller is the
    /// minter. The admin can always mint. Another minter uses part of its
    /// limit for the current epoch.
    pub fn mint(&mut self, contract: &ContractAddress, to: &ContractAddress, amount: i128) {
        ensure(amount >= 0, Error::NegativeAmount);

        let minter = get_caller();
        if minter != self.admin.get() {
            let mut minters = self.minters.at_mut(contract);
            let mut state = minters.at_mut(&minter);
            let config = state.config();

            // The first mint of an epoch gives the minter its full limit.
            // Every mint in a block computes the same epoch, so they all
            // agree on this.
            let epoch = current_epoch(&config);
            if state.epoch.try_get().none_if_missing() != Some(epoch) {
                state.epoch.set(&epoch);
                state.remaining.set(config.limit);
            }

            // A checked decrease: it throws now if the limit at the start of
            // the block is too small. Other mints by this minter in the block
            // merge with it, and the runtime excludes the one that would take
            // the total over the limit.
            state
                .remaining
                .try_strict_inc(-amount)
                .or_throw(Error::DailyLimitInsufficient);
        }

        ERC20Client::new(contract).mint(to, amount);
    }
}

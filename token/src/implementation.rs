//! A token that implements the standard Thruput token interfaces: `Token`,
//! `TokenAllowanceExpiry`, `TokenBurn`, `TokenMetadata`, and `TokenAdmin`.

use thruput_sdk::block::get_block_height;
use thruput_sdk::storage::{Balance, Deletable, Map, Node, Value};
use thruput_sdk::*;
use thruput_token_controls_if::{
    BurnEvent, Policy, SetAdminEvent, SetMinterEvent, TokenAdmin, TokenBurn, TokenControlsError,
};
use thruput_token_if::*;
use thruput_token_metadata_if::{Name, Symbol, TokenMetadata};

/// No standard interface declares this error, so export it to the spec.
#[contract_exception]
#[contract_type_spec(export)]
pub enum InitializationError {
    DecimalsTooLarge = 1,
}

/// The only policy this token supports: holders need no authorization, and
/// there is no clawback, as in the Soroban example.
const OPEN_POLICY: Policy = Policy {
    auth_required: false,
    auth_revocable: false,
    clawback_enabled: false,
};

#[contract_type]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct Config {
    /// Changes the admin and the minter.
    pub admin: ContractAddress,
    /// Mints tokens.
    pub minter: ContractAddress,
    pub name: Name,
    pub symbol: Symbol,
    pub decimals: u32,
}

/// An allowance and its optional expiry. The amount is a `Balance`, so a
/// change of zero writes nothing and creates no entry.
#[thruput_sdk::storage]
#[derive(thruput_sdk::Deletable)]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct Allowance {
    amount: Balance,
    expiry: Value<BlockHeight>,
}

#[thruput_sdk::storage]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct TokenContract {
    config: Value<Config>,
    balances: Map<ContractAddress, Balance>,
    allowances: Map<ContractAddress, Map<ContractAddress, Node<Allowance>>>,
    total_supply: Balance,
}

// Internal helpers. They do not check authorization.
impl TokenContract {
    fn init(&mut self, config: &Config) {
        ensure(
            self.config.try_get().none_if_missing().is_none(),
            TokenError::AlreadyInitialized,
        );
        ensure(config.decimals <= 18, InitializationError::DecimalsTooLarge);
        self.config.set_exclusive(config);
    }

    fn require_admin(&self) {
        ensure(
            get_caller() == self.config.get().admin,
            TokenControlsError::Unauthorized,
        );
    }

    fn require_minter(&self) {
        ensure(
            get_caller() == self.config.get().minter,
            TokenError::MustBeContractOwner,
        );
    }

    fn allowance_is_live(&self, owner: &ContractAddress, spender: &ContractAddress) -> bool {
        self.allowances
            .at(owner)
            .at(spender)
            .expiry
            .try_get()
            .none_if_missing()
            .is_none_or(|until| get_block_height() <= until)
    }

    /// The stored amount, whether or not it has expired.
    fn stored_allowance(&self, owner: &ContractAddress, spender: &ContractAddress) -> Amount {
        self.allowances.at(owner).at(spender).amount.get()
    }

    /// Spends from a live allowance. A zero amount always succeeds and
    /// writes nothing.
    fn spend_allowance(
        &mut self,
        owner: &ContractAddress,
        spender: &ContractAddress,
        amount: Amount,
    ) {
        ensure(
            amount == 0 || self.allowance_is_live(owner, spender),
            TokenError::TooLarge,
        );
        self.allowances
            .at_mut(owner)
            .at_mut(spender)
            .amount
            .try_decrease(amount)
            .or_throw(TokenError::TooLarge);
    }

    /// Deletes the allowance and its expiry under an exclusive lock, and
    /// returns the amount removed.
    fn remove_allowance(&mut self, owner: &ContractAddress, spender: &ContractAddress) -> Amount {
        let removed = self.stored_allowance(owner, spender);
        self.allowances
            .at_mut(owner)
            .at_mut(spender)
            .delete_exclusive();
        removed
    }

    /// Moves `amount` from `from` to `to`. The debit is checked now; the
    /// credit is a delta that merges with other transactions in the block.
    fn move_balance(&mut self, from: &ContractAddress, to: &ContractAddress, amount: Amount) {
        self.balances
            .at_mut(from)
            .try_decrease(amount)
            .or_throw(TokenError::TooLarge);
        self.balances
            .at_mut(to)
            .try_lazy_increase(amount)
            .or_throw(TokenError::TooLarge);
        TransferEvent::new(from, to, amount).log();
    }

    fn destroy(&mut self, from: &ContractAddress, amount: Amount) {
        self.balances
            .at_mut(from)
            .try_decrease(amount)
            .or_throw(TokenError::TooLarge);
        self.total_supply
            .try_decrease(amount)
            .or_throw(TokenError::TooLarge);
        BurnEvent::new(from, amount).log();
    }
}

#[contract]
impl Token for TokenContract {
    fn transfer(&mut self, receiver: &ContractAddress, amount: Amount) {
        check_amount(amount);
        self.move_balance(&get_caller(), receiver, amount);
    }

    fn transfer_from(
        &mut self,
        owner: &ContractAddress,
        receiver: &ContractAddress,
        amount: Amount,
    ) {
        check_amount(amount);
        self.spend_allowance(owner, &get_caller(), amount);
        self.move_balance(owner, receiver, amount);
    }

    fn adjust_allowance(&mut self, spender: &ContractAddress, difference: Difference) {
        let owner = get_caller();
        let mut owner_allowances = self.allowances.at_mut(&owner);
        let mut allowance = owner_allowances.at_mut(spender);
        let result = if difference >= 0 {
            allowance.amount.try_increase(difference)
        } else {
            let decrease = difference.checked_neg().or_throw(TokenError::TooLarge);
            allowance.amount.try_decrease(decrease)
        };
        result.or_throw(TokenError::TooLarge);
        AllowanceChangeEvent::new(&owner, spender, difference).log();
    }

    fn delete_allowance(&mut self, spender: &ContractAddress) {
        let owner = get_caller();
        let removed = self.remove_allowance(&owner, spender);
        AllowanceDeleteEvent::new(&owner, spender, removed).log();
    }

    fn delete_balance(&mut self) {
        let owner = get_caller();
        let mut balance = self.balances.at_mut(&owner);
        ensure(balance.get() == 0, TokenError::BalanceNotZero);
        balance.delete_exclusive();
    }

    fn allowance(&self, owner: &ContractAddress, spender: &ContractAddress) -> Amount {
        if self.allowance_is_live(owner, spender) {
            self.stored_allowance(owner, spender)
        } else {
            0
        }
    }

    fn get_balance_of(&self, addr: &ContractAddress) -> Amount {
        self.balances.at(addr).get()
    }

    fn get_balance(&self) -> Amount {
        self.balances.at(&get_caller()).get()
    }

    fn total_supply(&self) -> Amount {
        self.total_supply.get()
    }
}

#[contract]
impl TokenAllowanceExpiry for TokenContract {
    /// Sets the caller's allowance for `spender` to zero, spendable through
    /// block `until`. Follow it with `adjust_allowance` in the same
    /// transaction to set an expiring allowance.
    fn reset_allowance(&mut self, spender: &ContractAddress, until: BlockHeight) {
        let owner = get_caller();
        // The delete's exclusive lock also covers the expiry write and the
        // `adjust_allowance` that follows in the transaction.
        let removed = self.remove_allowance(&owner, spender);
        self.allowances
            .at_mut(&owner)
            .at_mut(spender)
            .expiry
            .set(&until);
        AllowanceResetEvent::new(&owner, spender, removed, until).log();
    }
}

#[contract]
impl TokenBurn for TokenContract {
    fn burn(&mut self, amount: Amount) {
        check_amount(amount);
        self.destroy(&get_caller(), amount);
    }

    fn burn_from(&mut self, owner: &ContractAddress, amount: Amount) {
        check_amount(amount);
        self.spend_allowance(owner, &get_caller(), amount);
        self.destroy(owner, amount);
    }
}

#[contract]
impl TokenMetadata for TokenContract {
    fn name(&self) -> Name {
        self.config.get().name
    }

    fn symbol(&self) -> Symbol {
        self.config.get().symbol
    }

    fn decimals(&self) -> u32 {
        self.config.get().decimals
    }
}

#[contract]
impl TokenAdmin for TokenContract {
    fn admin(&self) -> ContractAddress {
        self.config.get().admin
    }

    fn set_admin(&mut self, new_admin: &ContractAddress) {
        self.require_admin();
        let mut config = self.config.get();
        let admin = config.admin;
        config.admin = *new_admin;
        self.config.set_exclusive(&config);
        SetAdminEvent {
            admin: &admin,
            new_admin,
        }
        .log();
    }

    fn minter(&self) -> ContractAddress {
        self.config.get().minter
    }

    fn set_minter(&mut self, new_minter: &ContractAddress) {
        self.require_admin();
        let mut config = self.config.get();
        let minter = config.minter;
        config.minter = *new_minter;
        self.config.set_exclusive(&config);
        SetMinterEvent {
            minter: &minter,
            new_minter,
        }
        .log();
    }

    fn policy(&self) -> Policy {
        OPEN_POLICY
    }
}

#[contract]
pub trait FixtureInit {
    fn initialize(&mut self, administrator: &ContractAddress);
}
#[contract]
impl FixtureInit for TokenContract {
    fn initialize(&mut self, administrator: &ContractAddress) {
        self.init(&Config {
            admin: *administrator,
            minter: *administrator,
            name: "Example token".try_into().unwrap(),
            symbol: "TKN".try_into().unwrap(),
            decimals: 7,
        });
    }
}

#[contract]
impl TokenMint for TokenContract {
    fn mint(&mut self, receiver: &ContractAddress, amount: Amount) {
        check_amount(amount);
        self.require_minter();
        // The checked supply increase bounds every balance, so the lazy
        // credit cannot overflow.
        self.total_supply
            .try_increase(amount)
            .or_throw(TokenError::TooLarge);
        self.balances
            .at_mut(receiver)
            .try_lazy_increase(amount)
            .or_throw(TokenError::TooLarge);
        MintEvent::new(receiver, amount).log();
    }
}

#[contract]
pub trait TokenInit {
    /// The caller becomes the admin. Deploy and initialize in one
    /// transaction. Only the open policy is supported.
    fn initialize(
        &mut self,
        minter: &ContractAddress,
        name: Name,
        symbol: Symbol,
        decimals: u32,
        policy: Policy,
    );
}
#[contract]
impl TokenInit for TokenContract {
    /// The caller becomes the admin. Deploy and initialize in one
    /// transaction. Only the open policy is supported.
    fn initialize(
        &mut self,
        minter: &ContractAddress,
        name: Name,
        symbol: Symbol,
        decimals: u32,
        policy: Policy,
    ) {
        self.init(&Config {
            admin: get_caller(),
            minter: *minter,
            name,
            symbol,
            decimals,
        });
        // After `init`, so a second call throws `AlreadyInitialized`. An
        // abort undoes the write.
        ensure(
            !policy.auth_required && !policy.auth_revocable && !policy.clawback_enabled,
            TokenControlsError::InvalidPolicy,
        );
    }
}

thruput_interface_discovery_if::impl_interface_discovery!();

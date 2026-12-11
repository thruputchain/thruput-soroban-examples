//! A constant-product automated market maker (AMM) with a 0.3% swap fee, for
//! one pair of tokens. Depositors add both tokens and get pool shares. Anyone
//! can swap one token for the other. A share owner withdraws their part of
//! both tokens.

use thruput_erc20_if::ERC20Client;
use thruput_sdk::storage::{Balance, Map, Value};
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    AlreadyInitialized = 1,
    TokenOrder = 2,
    AmountBLessThanMin = 3,
    AmountAInvalid = 4,
    AmountsNotPositive = 5,
    NotEnoughToBuy = 6,
    InAmountOverMax = 7,
    InvariantDoesNotHold = 8,
    ReservesNotPositive = 9,
    InsufficientShares = 10,
    MinNotSatisfied = 11,
    Overflow = 12,
    NoSharesMinted = 13,
}

/// The pool's two tokens. `a` is less than `b`.
#[contract_type]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct Tokens {
    pub a: ContractAddress,
    pub b: ContractAddress,
}

/// The state that every deposit, swap, and withdrawal reads and writes.
#[contract_type]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct Pool {
    pub reserve_a: i128,
    pub reserve_b: i128,
    pub total_shares: i128,
}

#[thruput_sdk::storage]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct LiquidityPool {
    tokens: Value<Tokens>,
    pool: Value<Pool>,
    /// Pool shares by owner. The shares are not a token.
    shares: Map<ContractAddress, Balance>,
}

fn deposit_amounts(
    desired_a: i128,
    min_a: i128,
    desired_b: i128,
    min_b: i128,
    pool: &Pool,
) -> (i128, i128) {
    if pool.reserve_a == 0 && pool.reserve_b == 0 {
        return (desired_a, desired_b);
    }

    // Release guest builds do not check overflow, so the pool's math uses
    // checked operations that throw `Error::Overflow`. The SDK's
    // `checked_mul_div_i128` computes `a * b / d` with a 256-bit
    // intermediate, so a large product does not fail when the result fits.
    let amount_b =
        checked_mul_div_i128(desired_a, pool.reserve_b, pool.reserve_a).or_throw(Error::Overflow);
    if amount_b <= desired_b {
        ensure(amount_b >= min_b, Error::AmountBLessThanMin);
        (desired_a, amount_b)
    } else {
        let amount_a = checked_mul_div_i128(desired_b, pool.reserve_a, pool.reserve_b)
            .or_throw(Error::Overflow);
        ensure(
            amount_a <= desired_a && amount_a >= min_a,
            Error::AmountAInvalid,
        );
        (amount_a, desired_b)
    }
}

#[contract(throws = Error)]
impl LiquidityPool {
    /// Sets the token pair. `token_a` must be less than `token_b`. Deploy and
    /// initialize in one transaction (`thruput deploy --init initialize`).
    pub fn initialize(&mut self, token_a: &ContractAddress, token_b: &ContractAddress) {
        ensure(
            self.tokens.try_get().none_if_missing().is_none(),
            Error::AlreadyInitialized,
        );
        ensure(token_a < token_b, Error::TokenOrder);
        self.tokens.set_exclusive(&Tokens {
            a: *token_a,
            b: *token_b,
        });
        self.pool.set_exclusive(&Pool {
            reserve_a: 0,
            reserve_b: 0,
            total_shares: 0,
        });
    }

    #[contract(effect = "readOnly")]
    pub fn balance_shares(&self, user: &ContractAddress) -> i128 {
        self.shares.at(user).get()
    }

    /// Deposits up to `desired_a` and `desired_b` from the caller, at the
    /// pool's ratio, for new shares. The caller must first give the pool
    /// allowances of the desired amounts, in the same transaction.
    pub fn deposit(&mut self, desired_a: i128, min_a: i128, desired_b: i128, min_b: i128) {
        let to = get_caller();
        let tokens = self.tokens.get();
        let pool = self.pool.get();

        let (amount_a, amount_b) = deposit_amounts(desired_a, min_a, desired_b, min_b, &pool);
        // If one amount could be zero, one reserve could become zero, which
        // leads to a division by zero.
        ensure(amount_a > 0 && amount_b > 0, Error::AmountsNotPositive);

        let this = get_current_address();
        ERC20Client::new(&tokens.a).transfer_from(&to, &this, amount_a);
        ERC20Client::new(&tokens.b).transfer_from(&to, &this, amount_b);

        // Calculate how many new shares to mint.
        let balance_a = pool
            .reserve_a
            .checked_add(amount_a)
            .or_throw(Error::Overflow);
        let balance_b = pool
            .reserve_b
            .checked_add(amount_b)
            .or_throw(Error::Overflow);
        let new_total_shares = if pool.reserve_a > 0 && pool.reserve_b > 0 {
            let shares_a = checked_mul_div_i128(balance_a, pool.total_shares, pool.reserve_a)
                .or_throw(Error::Overflow);
            let shares_b = checked_mul_div_i128(balance_b, pool.total_shares, pool.reserve_b)
                .or_throw(Error::Overflow);
            shares_a.min(shares_b)
        } else {
            // The product of two `u128` values fits in a `U256`, and its
            // square root fits in an `i128`.
            let product =
                U256::from(balance_a.cast_unsigned()) * U256::from(balance_b.cast_unsigned());
            let root = u128::try_from(product.integer_sqrt()).or_throw(Error::Overflow);
            root.cast_signed()
        };

        // A small deposit can round down to no shares. The depositor would
        // give tokens and get no claim on the pool.
        ensure(new_total_shares > pool.total_shares, Error::NoSharesMinted);
        self.shares
            .at_mut(&to)
            .lazy_increase(new_total_shares - pool.total_shares);
        self.write_pool(balance_a, balance_b, new_total_shares);
    }

    /// Buys `out` of token A if `buy_a` is true, or of token B if it is
    /// false, for the other token. `in_max` is the most that the caller pays.
    /// The caller must first give the pool an allowance of `in_max` of the
    /// token it pays with, in the same transaction.
    pub fn swap(&mut self, buy_a: bool, out: i128, in_max: i128) {
        let to = get_caller();
        let tokens = self.tokens.get();
        let pool = self.pool.get();

        let (reserve_sell, reserve_buy) = if buy_a {
            (pool.reserve_b, pool.reserve_a)
        } else {
            (pool.reserve_a, pool.reserve_b)
        };
        // The pool cannot sell its whole reserve.
        ensure(reserve_buy > out, Error::NotEnoughToBuy);

        // Calculate how much the caller must sell to buy `out`.
        let n = reserve_sell.checked_mul(1000).or_throw(Error::Overflow);
        let d = reserve_buy
            .checked_sub(out)
            .and_then(|left| left.checked_mul(997))
            .or_throw(Error::Overflow);
        let sell_amount = checked_mul_div_i128(n, out, d)
            .and_then(|amount| amount.checked_add(1))
            .or_throw(Error::Overflow);
        ensure(sell_amount <= in_max, Error::InAmountOverMax);

        let (sell_token, buy_token) = if buy_a {
            (tokens.b, tokens.a)
        } else {
            (tokens.a, tokens.b)
        };
        ERC20Client::new(&sell_token).transfer_from(&to, &get_current_address(), sell_amount);

        let (balance_a, balance_b) = if buy_a {
            (
                pool.reserve_a,
                pool.reserve_b
                    .checked_add(sell_amount)
                    .or_throw(Error::Overflow),
            )
        } else {
            (
                pool.reserve_a
                    .checked_add(sell_amount)
                    .or_throw(Error::Overflow),
                pool.reserve_b,
            )
        };

        // The residue is the part of the amount sold that the invariant
        // counts after the fee, scaled by 1000 to avoid fractions.
        // Each factor fits in an `I256`. The product of two factors can be
        // larger, so it is checked.
        let residue_numerator = I256::from(997);
        let residue_denominator = I256::from(1000);
        let new_invariant_factor = |balance: i128, reserve: i128, out: i128| {
            let delta = I256::from(balance) - I256::from(reserve) - I256::from(out);
            let adj_delta = if delta > I256::ZERO {
                residue_numerator * delta
            } else {
                residue_denominator * delta
            };
            residue_denominator * I256::from(reserve) + adj_delta
        };

        let (out_a, out_b) = if buy_a { (out, 0) } else { (0, out) };
        let new_inv_a = new_invariant_factor(balance_a, pool.reserve_a, out_a);
        let new_inv_b = new_invariant_factor(balance_b, pool.reserve_b, out_b);
        let old_inv_a = residue_denominator * I256::from(pool.reserve_a);
        let old_inv_b = residue_denominator * I256::from(pool.reserve_b);
        let new_invariant = new_inv_a.checked_mul(new_inv_b).or_throw(Error::Overflow);
        let old_invariant = old_inv_a.checked_mul(old_inv_b).or_throw(Error::Overflow);
        ensure(new_invariant >= old_invariant, Error::InvariantDoesNotHold);

        ERC20Client::new(&buy_token).transfer(&to, out);

        let (new_reserve_a, new_reserve_b) = (balance_a - out_a, balance_b - out_b);
        ensure(
            new_reserve_a > 0 && new_reserve_b > 0,
            Error::ReservesNotPositive,
        );
        self.write_pool(new_reserve_a, new_reserve_b, pool.total_shares);
    }

    /// Burns `share_amount` of the caller's shares and sends the caller their
    /// part of both tokens. Returns the amounts of both tokens.
    pub fn withdraw(&mut self, share_amount: i128, min_a: i128, min_b: i128) -> (i128, i128) {
        let to = get_caller();
        let tokens = self.tokens.get();
        let pool = self.pool.get();

        self.shares
            .at_mut(&to)
            .try_decrease(share_amount)
            .or_throw(Error::InsufficientShares);

        // Calculate the amounts to withdraw.
        let out_a = checked_mul_div_i128(pool.reserve_a, share_amount, pool.total_shares)
            .or_throw(Error::Overflow);
        let out_b = checked_mul_div_i128(pool.reserve_b, share_amount, pool.total_shares)
            .or_throw(Error::Overflow);
        ensure(out_a >= min_a && out_b >= min_b, Error::MinNotSatisfied);

        ERC20Client::new(&tokens.a).transfer(&to, out_a);
        ERC20Client::new(&tokens.b).transfer(&to, out_b);
        self.write_pool(
            pool.reserve_a - out_a,
            pool.reserve_b - out_b,
            pool.total_shares - share_amount,
        );

        (out_a, out_b)
    }

    #[contract(effect = "readOnly")]
    pub fn get_reserves(&self) -> (i128, i128) {
        let pool = self.pool.get();
        (pool.reserve_a, pool.reserve_b)
    }
}

impl LiquidityPool {
    /// Writes the pool's new state. The exclusive write lets only one
    /// deposit, swap, or withdrawal land in a block. Each one prices against
    /// the reserves at the start of the block, so two in one block would both
    /// use a price that the other has already moved.
    fn write_pool(&mut self, reserve_a: i128, reserve_b: i128, total_shares: i128) {
        self.pool.set_exclusive(&Pool {
            reserve_a,
            reserve_b,
            total_shares,
        });
    }
}

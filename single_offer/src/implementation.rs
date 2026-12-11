//! Trading of one token pair between one seller and many buyers.
//!
//! How to use the contract:
//!
//! 1. The seller deploys the contract and calls `create` in one transaction,
//!    which makes the caller the seller and sets the token pair and price.
//! 2. The seller transfers any amount of `sell_token` to the contract. The
//!    seller may also update the price.
//! 3. A buyer gives the contract an allowance of `buy_token` and calls
//!    `trade`, in one transaction. The contract sends the `buy_token` to the
//!    seller and the `sell_token` to the buyer.
//! 4. The seller calls `withdraw` to take back any token the contract holds.

use thruput_erc20_if::ERC20Client;
use thruput_sdk::storage::Value;
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    AlreadyCreated = 1,
    ZeroPrice = 2,
    PriceTooLow = 3,
    NotSeller = 4,
    Overflow = 5,
}

/// An offer. If a seller wants to sell 1000 XLM for 100 USDC, `sell_price`
/// is 1000 and `buy_price` is 100 (or 100 and 10, or any other pair of
/// integers in a 10:1 ratio).
#[contract_type]
#[cfg_attr(feature = "dev", derive(Debug, PartialEq))]
pub struct Offer {
    /// The owner of the offer. Sells `sell_token` to get `buy_token`.
    pub seller: ContractAddress,
    pub sell_token: ContractAddress,
    pub buy_token: ContractAddress,
    /// The seller's price of the sell token, in any unit.
    pub sell_price: u32,
    /// The seller's price of the buy token, in any unit.
    pub buy_price: u32,
}

#[thruput_sdk::storage]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct SingleOffer {
    offer: Value<Offer>,
}

impl SingleOffer {
    /// Returns the offer if the caller is its seller.
    fn seller_offer(&self) -> Offer {
        let offer = self.offer.get();
        ensure(get_caller() == offer.seller, Error::NotSeller);
        offer
    }
}

#[contract(throws = Error)]
impl SingleOffer {
    /// Creates the offer, with the caller as the seller. Deploy and create in
    /// one transaction, so that no one else can create the offer first. See
    /// [`Offer`] for how the price works.
    pub fn create(
        &mut self,
        sell_token: &ContractAddress,
        buy_token: &ContractAddress,
        sell_price: u32,
        buy_price: u32,
    ) {
        ensure(
            self.offer.try_get().none_if_missing().is_none(),
            Error::AlreadyCreated,
        );
        ensure(sell_price != 0 && buy_price != 0, Error::ZeroPrice);
        self.offer.set_exclusive(&Offer {
            seller: get_caller(),
            sell_token: *sell_token,
            buy_token: *buy_token,
            sell_price,
            buy_price,
        });
    }

    /// Trades `buy_token_amount` of the buy token from the caller for the
    /// amount of the sell token that the price gives. `min_sell_token_amount`
    /// is the least that the buyer accepts. The caller must first give this
    /// contract an allowance of `buy_token_amount`, in the same transaction.
    pub fn trade(&mut self, buy_token_amount: i128, min_sell_token_amount: i128) {
        let buyer = get_caller();
        let offer = self.offer.get();

        // Compute the amount of the sell token that the buyer gets, rounded
        // down. Release guest builds do not check overflow, so the SDK's
        // checked `a * b / d` throws instead of wrapping. Its 256-bit
        // intermediate also lets a large product through when the result
        // fits.
        let sell_token_amount = checked_mul_div_i128(
            buy_token_amount,
            i128::from(offer.sell_price),
            i128::from(offer.buy_price),
        )
        .or_throw(Error::Overflow);
        ensure(
            sell_token_amount >= min_sell_token_amount,
            Error::PriceTooLow,
        );

        // The contract needs no balance checks: a transfer that fails aborts
        // the whole trade. The buy token goes from the buyer straight to the
        // seller, through the buyer's allowance to this contract.
        ERC20Client::new(&offer.buy_token).transfer_from(&buyer, &offer.seller, buy_token_amount);
        ERC20Client::new(&offer.sell_token).transfer(&buyer, sell_token_amount);
    }

    /// Sends `amount` of any token from this contract to the seller, so the
    /// seller can also recover a token sent by mistake. Only the seller can
    /// call it.
    pub fn withdraw(&mut self, token: &ContractAddress, amount: i128) {
        let offer = self.seller_offer();
        ERC20Client::new(token).transfer(&offer.seller, amount);
    }

    /// Updates the price. Only the seller can call it. The new price applies
    /// to trades from the next block.
    pub fn update_price(&mut self, sell_price: u32, buy_price: u32) {
        ensure(sell_price != 0 && buy_price != 0, Error::ZeroPrice);
        let mut offer = self.seller_offer();
        offer.sell_price = sell_price;
        offer.buy_price = buy_price;
        self.offer.set_exclusive(&offer);
    }

    /// Returns the offer.
    #[contract(effect = "readOnly")]
    pub fn get_offer(&self) -> Offer {
        self.offer.get()
    }
}

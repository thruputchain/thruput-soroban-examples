use alloc::{string::String, vec, vec::Vec};
use thruput_sdk::*;

/// A stateless contract. It stores nothing, so it needs no initializer.
pub struct HelloContract;

#[contract]
impl HelloContract {
    #[contract(effect = "readOnly")]
    pub fn hello(to: String) -> Vec<String> {
        vec![String::from("Hello"), to]
    }
}

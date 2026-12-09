use alloc::format;
use thruput_sdk::*;

pub struct Contract;

#[contract]
impl Contract {
    pub fn hello(value: &str) {
        // `log` sends bytes to the node's log, so format the message first.
        log(format!("Hello {value}").as_bytes());
    }
}

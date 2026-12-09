use thruput_sdk::*;

pub struct Contract;

#[contract]
impl Contract {
    // `debug_log!` prints in native builds and compiles to nothing in the
    // guest, where `value` is then unused.
    #[cfg_attr(target_arch = "riscv32", allow(unused_variables))]
    pub fn hello(value: &str) {
        debug_log!("Hello {}", value);
    }
}

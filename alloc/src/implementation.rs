use thruput_sdk::*;

pub struct AllocContract;

#[contract]
impl AllocContract {
    /// Allocates a temporary vector holding values (0..count), then computes and returns their sum.
    #[contract(effect = "readOnly")]
    pub fn sum(count: u32) -> u32 {
        let mut v1 = alloc::vec![];
        (0..count).for_each(|i| v1.push(i));

        // Release guest builds do not check overflow, so `checked_add` and
        // `unwrap` panic on overflow, as `+=` does in Soroban.
        let mut sum: u32 = 0;
        for i in v1 {
            sum = sum.checked_add(i).unwrap();
        }

        sum
    }
}

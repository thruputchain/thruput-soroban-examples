use alloc::{string::String, vec, vec::Vec};
use thruput_sdk::storage::Value;
use thruput_sdk::*;

/// Soroban's `Symbol`: a string of at most 32 bytes. A `Symbol` holds only
/// ASCII letters, digits and `_`, so that is 32 characters.
pub type Symbol = heapless::String<32>;

/// This is from the rust doc above the struct Test
#[contract_type]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Test {
    pub a: u32,
    pub b: bool,
    pub c: Symbol,
}

#[contract_type]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SimpleEnum {
    First = 0,
    Second = 1,
    Third = 2,
}

#[contract_type]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoyalCard {
    Jack = 11,
    Queen = 12,
    King = 13,
}

#[contract_type]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TupleStruct(pub Test, pub SimpleEnum);

#[contract_type]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComplexEnum {
    Struct(Test) = 0,
    Tuple(TupleStruct) = 1,
    Enum(SimpleEnum) = 2,
    Asset(ContractAddress, i128) = 3,
    Void = 4,
}

#[contract_type]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComplexEnum2 {
    Stellar(ContractAddress) = 0,
    Other(Symbol) = 1,
}

#[contract_type]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ComplexEnum3 {
    Some(ContractAddress, i128) = 0,
    None = 1,
}

#[contract_type]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ComplexStruct {
    pub admin: ContractAddress,
    pub a64: u64,
    pub assets_vec: Vec<ComplexEnum2>,
    pub base_asset: ComplexEnum2,
    pub a32: u32,
    pub b32: u32,
    pub c32: u32,
    pub complex_enum3: ComplexEnum3,
}

#[contract_exception]
pub enum Error {
    /// Please provide an odd number
    NumberMustBeOdd = 1,
}

#[derive(Event, Clone, Debug)]
pub struct AuthEvent {
    #[topic]
    pub hello: ContractAddress,
    pub world: Symbol,
}

#[derive(Debug)]
#[thruput_sdk::storage]
pub struct CustomTypesContract {
    count: Value<u32>,
}

#[contract(throws = Error, emits(AuthEvent))]
impl CustomTypesContract {
    pub fn hello(hello: Symbol) -> Symbol {
        hello
    }

    /// The caller is the address that authorizes the call.
    pub fn auth(world: Symbol) -> ContractAddress {
        let addr = get_caller();
        // Emit test event
        log_event(&AuthEvent { hello: addr, world });

        addr
    }

    // get current count
    #[contract(effect = "readOnly")]
    pub fn get_count(&self) -> u32 {
        self.count.try_get().none_if_missing().unwrap_or(0)
    }

    // increment count and return new one
    pub fn inc(&mut self) -> u32 {
        let count = self.get_count().checked_add(1).unwrap();
        self.count.set_exclusive(&count);
        count
    }

    pub fn woid() {
        // do nothing
    }

    pub fn u32_fail_on_even(u32_: u32) -> u32 {
        if u32_ % 2 == 1 {
            u32_
        } else {
            throw(Error::NumberMustBeOdd)
        }
    }

    pub fn u32_(u32_: u32) -> u32 {
        u32_
    }

    pub fn i32_(i32_: i32) -> i32 {
        i32_
    }

    pub fn i64_(i64_: i64) -> i64 {
        i64_
    }

    /// Example contract method which takes a struct
    pub fn strukt_hel(strukt: Test) -> Vec<Symbol> {
        vec![Symbol::try_from("Hello").unwrap(), strukt.c]
    }

    pub fn strukt(strukt: Test) -> Test {
        strukt
    }

    pub fn simple(simple: SimpleEnum) -> SimpleEnum {
        simple
    }

    pub fn complex(complex: ComplexEnum) -> ComplexEnum {
        complex
    }

    pub fn addresse(addresse: ContractAddress) -> ContractAddress {
        addresse
    }

    pub fn bytes(bytes: Vec<u8>) -> Vec<u8> {
        bytes
    }

    pub fn bytes_n(bytes_n: [u8; 9]) -> [u8; 9] {
        bytes_n
    }

    pub fn card(card: RoyalCard) -> RoyalCard {
        card
    }

    pub fn boolean(boolean: bool) -> bool {
        boolean
    }

    /// Negates a boolean value
    pub fn not(boolean: bool) -> bool {
        !boolean
    }

    pub fn i128(i128: i128) -> i128 {
        i128
    }

    pub fn u128(u128: u128) -> u128 {
        u128
    }

    pub fn multi_args(a: u32, b: bool) -> u32 {
        if b { a } else { 0 }
    }

    pub fn map(map: Vec<(u32, bool)>) -> Vec<(u32, bool)> {
        map
    }

    pub fn vec(vec: Vec<u32>) -> Vec<u32> {
        vec
    }

    pub fn tuple(tuple: (Symbol, u32)) -> (Symbol, u32) {
        tuple
    }

    /// Example of an optional argument
    pub fn option(option: Option<u32>) -> Option<u32> {
        option
    }

    pub fn u256(u256: U256) -> U256 {
        u256
    }

    pub fn i256(i256: I256) -> I256 {
        i256
    }

    pub fn string(string: String) -> String {
        string
    }

    pub fn tuple_strukt(tuple_strukt: TupleStruct) -> TupleStruct {
        tuple_strukt
    }

    pub fn complex_struct(config: ComplexStruct) -> ComplexStruct {
        config
    }
}

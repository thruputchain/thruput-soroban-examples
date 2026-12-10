use other_custom_types::*;
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("OTHER_CUSTOM_TYPES_NONCE");

fn caller() -> ContractAddress {
    ContractAddress::named("caller")
}

fn symbol(s: &str) -> Symbol {
    Symbol::try_from(s).unwrap()
}

fn test_struct() -> Test {
    Test {
        a: 7,
        b: true,
        c: symbol("c"),
    }
}

/// Deploys the contract and commits the block, so later transactions see it.
fn deploy(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) -> ContractAddress {
    let hash = *contract_hash;
    let address = env
        .transact(|tx| {
            tx.call(&caller())
                .run(move || deploy_contract(&NONCE, &hash))
        })
        .assert_return_as::<ContractAddress>();
    env.advance_block();
    address
}

// Both test entry points call these functions with their registered contract.

/// The Soroban test: an odd number is returned.
pub fn returns_odd_number(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);
    let result = env.transact(|tx| {
        tx.call(&caller())
            .run(move || CustomTypesContractClient::new(&address).u32_fail_on_even(1))
    });
    assert_eq!(result.assert_return_as::<u32>(), 1);
}

/// An even number throws `Error::NumberMustBeOdd`.
pub fn rejects_even_number(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);
    let result = env.transact(|tx| {
        tx.call(&caller())
            .run(move || CustomTypesContractClient::new(&address).u32_fail_on_even(2))
    });
    assert_eq!(result.assert_abort_as::<Error>(), Error::NumberMustBeOdd);
}

/// Each method returns its argument, so each type encodes and decodes.
pub fn round_trips_every_type(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);
    env.transact(|tx| {
        tx.call(&caller()).run(move || {
            let client = CustomTypesContractClient::new(&address);
            let asset = ContractAddress::named("asset");

            assert_eq!(client.hello(symbol("Dev")), symbol("Dev"));
            client.woid();
            assert_eq!(client.u32_(u32::MAX), u32::MAX);
            assert_eq!(client.i32_(i32::MIN), i32::MIN);
            assert_eq!(client.i64_(i64::MIN), i64::MIN);
            assert_eq!(
                client.strukt_hel(test_struct()),
                vec![symbol("Hello"), symbol("c")]
            );
            assert_eq!(client.strukt(test_struct()), test_struct());
            assert_eq!(client.simple(SimpleEnum::Second), SimpleEnum::Second);
            for complex in [
                ComplexEnum::Struct(test_struct()),
                ComplexEnum::Tuple(TupleStruct(test_struct(), SimpleEnum::Third)),
                ComplexEnum::Enum(SimpleEnum::First),
                ComplexEnum::Asset(asset, -5),
                ComplexEnum::Void,
            ] {
                assert_eq!(client.complex(complex.clone()), complex);
            }
            assert_eq!(client.addresse(asset), asset);
            assert_eq!(client.bytes(vec![0, 1, 255]), vec![0, 1, 255]);
            assert_eq!(client.bytes_n([9; 9]), [9; 9]);
            assert_eq!(client.card(RoyalCard::Queen), RoyalCard::Queen);
            assert!(client.boolean(true));
            assert!(client.not(false));
            assert_eq!(client.i128(i128::MIN), i128::MIN);
            assert_eq!(client.u128(u128::MAX), u128::MAX);
            assert_eq!(client.multi_args(5, true), 5);
            assert_eq!(client.multi_args(5, false), 0);
            assert_eq!(
                client.map(vec![(1, true), (2, false)]),
                vec![(1, true), (2, false)]
            );
            assert_eq!(client.vec(vec![1, 2, 3]), vec![1, 2, 3]);
            assert_eq!(client.tuple((symbol("t"), 3)), (symbol("t"), 3));
            assert_eq!(client.option(Some(4)), Some(4));
            assert_eq!(client.option(None), None);
            assert_eq!(client.u256(U256::MAX), U256::MAX);
            assert_eq!(client.i256(I256::MIN), I256::MIN);
            assert_eq!(client.string(String::from("any text")), "any text");
            let tuple_strukt = TupleStruct(test_struct(), SimpleEnum::First);
            assert_eq!(client.tuple_strukt(tuple_strukt.clone()), tuple_strukt);
            let complex_struct = ComplexStruct {
                admin: asset,
                a64: u64::MAX,
                assets_vec: vec![
                    ComplexEnum2::Stellar(asset),
                    ComplexEnum2::Other(symbol("other")),
                ],
                base_asset: ComplexEnum2::Other(symbol("base")),
                a32: 1,
                b32: 2,
                c32: 3,
                complex_enum3: ComplexEnum3::Some(asset, -5),
            };
            assert_eq!(
                client.complex_struct(complex_struct.clone()),
                complex_struct
            );
            let empty = ComplexStruct {
                assets_vec: vec![],
                complex_enum3: ComplexEnum3::None,
                ..complex_struct
            };
            assert_eq!(client.complex_struct(empty.clone()), empty);
        })
    })
    .assert_success();
}

/// `auth` returns its caller and emits `AuthEvent` with the caller as the
/// `hello` topic, for each caller.
pub fn auth_names_the_caller(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);

    for name in ["alice", "bob"] {
        let user = ContractAddress::named(name);
        let result = env.transact(|tx| {
            tx.call(&user)
                .run(move || CustomTypesContractClient::new(&address).auth(symbol("world")))
        });
        assert_eq!(result.assert_return_as::<ContractAddress>(), user);
        let events = result.filter_events::<AuthEvent>(&address);
        assert_eq!(events.len(), 1);
        let hello: &ContractAddress = events[0].topic(1).unwrap().into();
        assert_eq!(hello, &user);
        assert_eq!(events[0].payload().world, symbol("world"));
    }
}

/// `inc` returns 1 and then 2, and `get_count` reads the stored count.
pub fn counts(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);
    let client = move || CustomTypesContractClient::new(&address);

    for expected in 1..=2u32 {
        let result = env.transact(|tx| tx.call(&caller()).run(move || client().inc()));
        assert_eq!(result.assert_return_as::<u32>(), expected);
        env.advance_block();
    }
    let result = env.transact(|tx| tx.call(&caller()).run(move || client().get_count()));
    assert_eq!(result.assert_return_as::<u32>(), 2);
}

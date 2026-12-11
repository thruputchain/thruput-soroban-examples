use ark_bn254::{G1Affine, G2Affine};
use ark_ff::UniformRand;
use ark_serialize::CanonicalSerialize;
use import_ark_bn254::{Bn254ContractClient, Error, MockProof};
use thruput_sdk::*;

static NONCE: SHA256Hash = thruput_sdk::sha256_static!("BN254_NONCE");

/// The most gas that one transaction can use on a chain (`max_tx_gas`).
const MAX_TX_GAS: u64 = 1_000_000_000;

fn caller() -> ContractAddress {
    ContractAddress::named("caller")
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

/// Serializes two points as the contract expects them.
fn proof(g1: G1Affine, g2: G2Affine) -> MockProof {
    let mut proof = MockProof {
        g1: [0; 64],
        g2: [0; 128],
    };
    g1.serialize_uncompressed(&mut proof.g1[..]).unwrap();
    g2.serialize_uncompressed(&mut proof.g2[..]).unwrap();
    proof
}

/// Calls `mock_verify`, and returns its result with the gas that the call
/// used. Native contract code is not metered, so only the guest number
/// counts. A test transaction has no gas limit, so `random_points` checks
/// the gas against the chain's limit.
fn mock_verify(
    env: &TestEnvironmentHandle,
    address: ContractAddress,
    proof: MockProof,
) -> TransactResult {
    env.transact(|tx| {
        tx.call(&caller()).run(move || {
            let before = stats::gas_remaining();
            let result = Bn254ContractClient::new(&address).mock_verify(proof);
            (result, before - stats::gas_remaining())
        })
    })
}

// Both test entry points call these functions with their registered contract.

/// The Soroban test: random points do not pair to 1.
pub fn random_points(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) -> u64 {
    let address = deploy(env, contract_hash);
    let mut rng = ark_std::test_rng();
    let points = proof(G1Affine::rand(&mut rng), G2Affine::rand(&mut rng));

    let (result, gas) = mock_verify(env, address, points).assert_return_as::<(bool, u64)>();
    assert!(!result);
    assert!(
        gas < MAX_TX_GAS,
        "the pairing does not fit in a transaction"
    );
    gas
}

/// A pairing with the identity point is 1.
pub fn identity_pairs_to_one(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);
    let mut rng = ark_std::test_rng();
    let points = proof(G1Affine::identity(), G2Affine::rand(&mut rng));

    let (result, _) = mock_verify(env, address, points).assert_return_as::<(bool, u64)>();
    assert!(result);
}

/// Bytes that are not a point on the curve throw `Error::InvalidPoint`.
pub fn invalid_point(env: &TestEnvironmentHandle, contract_hash: &SHA256Hash) {
    let address = deploy(env, contract_hash);
    let mut rng = ark_std::test_rng();
    let mut points = proof(G1Affine::rand(&mut rng), G2Affine::rand(&mut rng));
    points.g1[0] ^= 1;

    let result = mock_verify(env, address, points);
    assert_eq!(result.assert_abort_as::<Error>(), Error::InvalidPoint);
}

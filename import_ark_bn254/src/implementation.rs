//! A contract that runs a BN254 pairing with the arkworks crates. Thruput has
//! no host function for this curve, so the whole pairing runs as contract
//! code in the guest.

use ark_bn254::{Bn254, Fq12, G1Affine, G2Affine};
use ark_ec::pairing::Pairing;
use ark_ff::Field;
use ark_serialize::CanonicalDeserialize;
use thruput_sdk::*;

#[contract_exception]
pub enum Error {
    /// A point is not a valid uncompressed point on the curve.
    InvalidPoint = 1,
}

/// A mock proof: one point of each group, in arkworks' uncompressed form.
#[contract_type]
#[derive(Clone, Copy)]
#[cfg_attr(feature = "dev", derive(Debug))]
pub struct MockProof {
    pub g1: [u8; 64],
    pub g2: [u8; 128],
}

pub struct Bn254Contract;

#[contract(throws = Error)]
impl Bn254Contract {
    /// Pairs the two points and returns whether the result is 1. This is not
    /// a real proof system. It shows that the curve operations run in a
    /// contract.
    #[contract(effect = "readOnly")]
    pub fn mock_verify(proof: MockProof) -> bool {
        let g1 = G1Affine::deserialize_uncompressed(&proof.g1[..])
            .ok()
            .or_throw(Error::InvalidPoint);
        let g2 = G2Affine::deserialize_uncompressed(&proof.g2[..])
            .ok()
            .or_throw(Error::InvalidPoint);
        Bn254::pairing(g1, g2).0 == Fq12::ONE
    }
}

/// ref:https://github.com/GuidoDipietro/solana-ed25519-secp256k1-sig-verification
use crate::errors::error::ErrorCode;
use anchor_lang::prelude::*;
use anchor_lang::solana_program::keccak;
use hex;

/// Verifies a Merkle proof.
/// - `leaf`: The leaf node (e.g., "account_id + amount").
/// - `root`: The root of the Merkle tree.
/// - `proof`: The Merkle proof (an array of sibling hashes).
/// Returns `true` if the proof is valid, `false` otherwise.
pub fn verify_merkle_proof(leaf: String, root: &String, proof: &Vec<String>) -> bool {
    let mut hash = keccak::hash(leaf.as_bytes()).0.to_vec();
    for sibling in proof {
        let sibling_hash = hex::decode(sibling).expect("Invalid hex in Merkle proof.");
        if hash < sibling_hash {
            hash = keccak::hash(&[hash.as_slice(), sibling_hash.as_slice()].concat())
                .0
                .to_vec();
        } else {
            hash = keccak::hash(&[sibling_hash.as_slice(), hash.as_slice()].concat())
                .0
                .to_vec();
        }
    }
    hex::encode(hash) == *root
}

use sha2::{Digest, Sha256};

use crate::bn::{BigNum, Bn};

pub fn sha256_to_bn(data: impl AsRef<[u8]>) -> BigNum {
    let hash = Sha256::digest(data);
    let mut hash: [u8; 32] = hash.into(); // most significat byte first
    hash.reverse();
    Bn::from_bytes(hash)
}

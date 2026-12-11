use std::{
    fs::File,
    io::{self, Read},
};

use crate::bn::BigNum;

pub fn get_random_bytes(buffer: &mut [u8]) -> io::Result<&mut [u8]> {
    let mut f = File::open("/dev/hwrng")?;
    f.read_exact(buffer)?;
    Ok(buffer)
}

impl BigNum {
    pub fn os_random(bits: usize) -> io::Result<BigNum> {
        let mut limbs = vec![0u8; bits.div_ceil(8)];
        get_random_bytes(&mut limbs)?;
        Ok(BigNum::from_bytes(&limbs))
    }
}

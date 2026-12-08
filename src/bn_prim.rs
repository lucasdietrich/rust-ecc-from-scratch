use std::ops::{Add, Shl, Sub};

use crate::bn::BigNum;

impl From<u64> for BigNum {
    fn from(value: u64) -> Self {
        BigNum::new(vec![value])
    }
}

impl Add<u64> for &BigNum {
    type Output = BigNum;

    fn add(self, rhs: u64) -> Self::Output {
        self + &rhs.into()
    }
}

impl Sub<u64> for &BigNum {
    type Output = BigNum;

    fn sub(self, rhs: u64) -> Self::Output {
        self - &rhs.into()
    }
}

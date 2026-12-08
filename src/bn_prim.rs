use std::ops::{Add, Sub};

use crate::bn::BigNum;

impl Add<u64> for &BigNum {
    type Output = BigNum;

    fn add(self, rhs: u64) -> Self::Output {
        let bn_rhs = BigNum::new(vec![rhs]);
        self + &bn_rhs
    }
}

impl Sub<u64> for &BigNum {
    type Output = BigNum;

    fn sub(self, rhs: u64) -> Self::Output {
        let bn_rhs = BigNum::new(vec![rhs]);
        self - &bn_rhs
    }
}
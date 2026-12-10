use std::ops::{Add, Div, Mul, Rem, Sub};

use crate::bn::BigNum;

impl From<u64> for BigNum {
    fn from(value: u64) -> Self {
        BigNum::new(vec![value])
    }
}

impl Add<u64> for &BigNum {
    type Output = BigNum;

    fn add(self, rhs: u64) -> Self::Output {
        let rhs: BigNum = rhs.into();
        self + rhs
    }
}

impl Sub<u64> for &BigNum {
    type Output = BigNum;

    fn sub(self, rhs: u64) -> Self::Output {
        let rhs: BigNum = rhs.into();
        self - rhs
    }
}

impl Mul<u64> for &BigNum {
    type Output = BigNum;

    fn mul(self, rhs: u64) -> Self::Output {
        let rhs: BigNum = rhs.into();
        self * rhs
    }
}

impl Div<u64> for &BigNum {
    type Output = BigNum;

    fn div(self, rhs: u64) -> Self::Output {
        let rhs: BigNum = rhs.into();
        self / rhs
    }
}

impl Rem<u64> for &BigNum {
    type Output = BigNum;

    fn rem(self, rhs: u64) -> Self::Output {
        let rhs: BigNum = rhs.into();
        self % rhs
    }
}

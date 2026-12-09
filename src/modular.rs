// modular arithmetic

use std::{fmt::Display, ops::{Add, Mul, Sub}};
use crate::bn::{AsBigNum, BigNum};

pub struct Residue<'m> {
    number: BigNum,
    modulus: &'m BigNum,
}

impl AsBigNum for Residue<'_> {
    fn as_bn(&self) -> &BigNum {
        &self.number
    }
}

impl<'a> Residue<'a> {
    pub fn new(number: &BigNum, modulus: &'a BigNum) -> Residue<'a> {
        let number = number % modulus;
        Residue { number, modulus }
    }

    // Return the inverse of the number with add (+) operation
    pub fn add_inv(&self) -> Residue<'a> {
        let bn = self.modulus - &self.number;
        Residue::new(&bn, self.modulus)
    }
}

impl<'a, T: AsBigNum> Add<T> for Residue<'a> {
    type Output = Residue<'a>;

    fn add(self, rhs: T) -> Self::Output {
        let sum = &self.number + rhs.as_bn();
        Residue::new(&sum, self.modulus)
    }
}

// impl<'a> Add<&Residue<'a>> for &Residue<'a> {
//     type Output = Residue<'a>;

//     fn add(self, rhs: &Residue<'a>) -> Self::Output {
//         let sum = &self.number + &rhs.number;
//         Residue::new(&sum, self.modulus)
//     }
// }

impl<'a, T: AsBigNum> Sub<T> for Residue<'a> {
    type Output = Residue<'a>;

    fn sub(self, rhs: T) -> Self::Output {
        let rhs = rhs.as_bn();
        let number = if rhs > &self.number {
            let inv_rhs = Residue::new(rhs, self.modulus).add_inv();
            &self.number + &inv_rhs.number
        } else {
            &self.number - rhs
        };
        
        Residue::new(&number, self.modulus)
    }
}

impl<'a> Mul<&Residue<'a>> for &Residue<'a> {
    type Output = Residue<'a>;

    fn mul(self, rhs: &Residue<'a>) -> Self::Output {
        let mul = &self.number * &rhs.number;
        Residue::new(&mul, self.modulus)
    }
}

// impl Mul/Div residue

impl Display for Residue<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} [mod {}]", &self.number, self.modulus)
    }
}
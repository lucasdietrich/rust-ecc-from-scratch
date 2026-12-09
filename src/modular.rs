// modular arithmetic

use std::{fmt::Display, ops::{Add, Mul, Sub}};
use crate::bn::{BigNum};

pub struct Residue<'m> {
    number: BigNum,
    modulus: &'m BigNum,
}

impl AsRef<BigNum> for Residue<'_> {
    fn as_ref(&self) -> &BigNum {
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

impl<'a, T: AsRef<BigNum>> Add<T> for Residue<'a> {
    type Output = Residue<'a>;

    fn add(self, rhs: T) -> Self::Output {
        let sum = &self.number + rhs.as_ref();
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

impl<'a, T: AsRef<BigNum>> Sub<T> for Residue<'a> {
    type Output = Residue<'a>;

    fn sub(self, rhs: T) -> Self::Output {
        let rhs = rhs.as_ref();
        let number = if rhs > &self.number {
            let inv_rhs = Residue::new(rhs, self.modulus).add_inv();
            &self.number + &inv_rhs.number
        } else {
            &self.number - rhs
        };
        
        Residue::new(&number, self.modulus)
    }
}

impl<'a, T: AsRef<BigNum>> Mul<T> for &Residue<'a> {
    type Output = Residue<'a>;

    fn mul(self, rhs: T) -> Self::Output {
        let mul = &self.number * rhs.as_ref();
        Residue::new(&mul, self.modulus)
    }
}

// impl Mul/Div residue if modulus is prime

impl Display for Residue<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} [mod {}]", &self.number, self.modulus)
    }
}
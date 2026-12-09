// modular arithmetic

use std::{fmt::Display, ops::{Add, Div, Mul, Sub}};
use crate::{bn::BigNum, groups::cyclic::CyclicGroup, maths::{Group, Modular}};

pub struct Residue<'g, G: Modular = CyclicGroup> {
    number: G::Elem,
    modular: &'g G,
}

// implement AsRef<BigNum> if G type is Elem
impl<G: Modular<Elem = BigNum>> AsRef<BigNum> for Residue<'_, G> {
    fn as_ref(&self) -> &BigNum {
        &self.number.as_ref()
    }
}

impl<'g, G: Modular> Residue<'g, G> {
    pub fn new(number: &BigNum, group: &'g G) -> Residue<'g, G> {
        let number = number % group.modulus();
        Residue { number: number.into(), modular: group }
    }

    // Return the inverse of the number with add (+) operation
    pub fn add_inv(&self) -> Residue<'g, G> {
        let bn = self.modular.modulus().as_ref() - &self.number;
        Residue::new(&bn, self.modular)
    }
}

impl<'g, G: Modular + Group> Residue<'g, G> {
    pub fn mul_inv(&self) -> Residue<'g, G> {
        let inv = self.modular.inverse(&self.number);
        Residue::new(inv.as_ref(), self.modular)
    }
}

impl<'a, G: Modular, T: AsRef<BigNum>> Add<T> for Residue<'a, G> {
    type Output = Residue<'a, G>;

    fn add(self, rhs: T) -> Self::Output {
        let sum = self.number.as_ref() + rhs.as_ref();
        Residue::new(&sum, self.modular)
    }
}

impl<'a, G: Modular, T: AsRef<BigNum>> Sub<T> for Residue<'a, G> {
    type Output = Residue<'a, G>;

    fn sub(self, rhs: T) -> Self::Output {
        let rhs = rhs.as_ref();
        let lhs = self.number.as_ref();
        let number = if rhs > lhs {
            let inv_rhs = Residue::new(rhs, self.modular).add_inv();
            lhs + inv_rhs.number.as_ref()
        } else {
            lhs - rhs
        };
        
        Residue::new(&number, self.modular)
    }
}

impl<'a, G: Modular<Elem = BigNum>, T: AsRef<BigNum>> Mul<T> for &Residue<'a, G> {
    type Output = Residue<'a, G>;

    fn mul(self, rhs: T) -> Self::Output {
        self.modular.op(&self.number, rhs.as_ref());
        let mul = &self.number * rhs.as_ref();
        Residue::new(&mul, self.modular)
    }
}

impl<'a, P: Modular<Elem = BigNum> + Group, T: AsRef<BigNum>> Div<T> for &Residue<'a, P> {
    type Output = Residue<'a, P>;

    fn div(self, rhs: T) -> Self::Output {
        let rhs = Residue::new(rhs.as_ref(), self.modular);
        self * rhs.mul_inv()
    }
}

impl<G: Modular> Display for Residue<'_, G> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} [mod {}]", &self.number.as_ref(), self.modular.modulus().as_ref())
    }
}
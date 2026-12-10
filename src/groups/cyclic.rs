use crate::{
    bn::BigNum,
    maths::{Group, Modular, Monoid, Semigroup, group_scalar_pow},
};

// (Z/aZ, +)

#[derive(Clone)]
pub struct CyclicGroup {
    pub modulus: BigNum,
}

impl CyclicGroup {
    pub fn new(modulus: BigNum) -> CyclicGroup {
        CyclicGroup { modulus }
    }
}

impl Semigroup for CyclicGroup {
    type Elem = BigNum;

    fn op(&self, lhs: &Self::Elem, rhs: &Self::Elem) -> Self::Elem {
        &(lhs + rhs) % &self.modulus
    }
}

impl Monoid for CyclicGroup {
    fn identity(&self) -> Self::Elem {
        BigNum::zero()
    }
}

impl Group for CyclicGroup {
    fn inverse(&self, a: &Self::Elem) -> Self::Elem {
        &self.modulus - a
    }
}

impl Modular for CyclicGroup {
    fn modulus(&self) -> &Self::Elem {
        &self.modulus
    }
}

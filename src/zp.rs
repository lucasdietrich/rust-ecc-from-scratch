use crate::{bn::{BigNum, ZMulGroup}, maths::{Group, Monoid, Semigroup, group_scalar_pow}};

pub struct ZpGroup {
    pub prime: BigNum
}

impl ZpGroup {
    pub fn prime25519() -> ZpGroup {
        // prime = 2²⁵⁵ - 19
        let prime = &ZMulGroup::pow(2, &BigNum::from(255)) - &19.into();
        ZpGroup { prime }
    }
}

impl Semigroup for ZpGroup {
    type Elem = BigNum;

    fn op(&self, lhs: &Self::Elem, rhs: &Self::Elem) -> Self::Elem {
        &(lhs * rhs) % &self.prime
    }
}

impl Monoid for ZpGroup {
    fn get_identity(&self) -> Self::Elem {
        BigNum::one()
    }
}

impl Group for ZpGroup {
    fn inverse(&self, a: &Self::Elem) -> Self::Elem {
        // with p prime, it exists (a, b) in Z² as ax + bp = 1 => 1/a exists
        // fermat's little theorem states that a^(p-1)= 1 [mod p] => 1/a = a^(p-2) [mod p]
        group_scalar_pow(self, &(&self.prime - &2.into()), a)
    }
}
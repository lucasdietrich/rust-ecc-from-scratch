use crate::{
    bn::{BigNum, ZMulGroup},
    elem::Elem,
    maths::{Field, Group, Modular, Monoid, Multiplicative, Ring, Semigroup, group_scalar_pow},
};

pub type Fp<'g> = Elem<'g, FpGroup>;

// Field(Z/pZ*,+,*) with p prime
#[derive(Clone)]
pub struct FpGroup {
    pub prime: BigNum,
}

impl FpGroup {
    pub fn prime25519() -> FpGroup {
        // prime = 2²⁵⁵ - 19
        let nineteen: BigNum = 19.into();
        let prime = &ZMulGroup::pow(2, &BigNum::from(255)) - nineteen;
        FpGroup { prime }
    }

    pub fn new_unchecked(prime: BigNum) -> FpGroup {
        FpGroup { prime }
    }
}

// (Z/pZ, +): the additive group of the field, `Ring::multiplicative` gives the product
impl Semigroup for FpGroup {
    type Elem = BigNum;

    fn op(&self, lhs: &Self::Elem, rhs: &Self::Elem) -> Self::Elem {
        &(lhs + rhs) % &self.prime
    }
}

impl Monoid for FpGroup {
    fn identity(&self) -> Self::Elem {
        BigNum::zero()
    }
}

impl Group for FpGroup {
    fn inverse(&self, a: &Self::Elem) -> Self::Elem {
        &self.prime - a.as_ref()
    }
}

impl Semigroup for Multiplicative<'_, FpGroup> {
    type Elem = BigNum;

    fn op(&self, lhs: &Self::Elem, rhs: &Self::Elem) -> Self::Elem {
        &(lhs * rhs) % &self.0.prime
    }
}

impl Monoid for Multiplicative<'_, FpGroup> {
    fn identity(&self) -> Self::Elem {
        BigNum::one()
    }
}

impl Group for Multiplicative<'_, FpGroup> {
    fn inverse(&self, a: &Self::Elem) -> Self::Elem {
        let two: BigNum = 2.into();
        // with p prime, it exists (a, b) in Z² as ax + bp = 1 => 1/a exists
        // fermat's little theorem states that a^(p-1)= 1 [mod p] => 1/a = a^(p-2) [mod p]
        group_scalar_pow(self, &(&self.0.prime - two), a)
    }
}

impl Modular for FpGroup {
    fn modulus(&self) -> &Self::Elem {
        &self.prime
    }
}

impl Modular for Multiplicative<'_, FpGroup> {
    fn modulus(&self) -> &Self::Elem {
        &self.0.prime
    }
}

impl Ring for FpGroup {
    type Multiplicative<'a>
        = Multiplicative<'a, FpGroup>
    where
        Self: 'a;

    fn multiplicative(&self) -> Multiplicative<'_, Self> {
        Multiplicative(self)
    }
}

impl Field for FpGroup {
    fn inv(&self, a: &Self::Elem) -> Option<Self::Elem> {
        Some(self.multiplicative().inverse(a))

        // TODO what to do with zero ??
        // if a.is_zero() {
        //     None
        // } else {
        //     Some(self.multiplicative().inverse(a))
        // }
    }
}

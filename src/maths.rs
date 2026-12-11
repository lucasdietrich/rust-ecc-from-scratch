use crate::{bits::BitsIterator, bn::BigNum};

pub trait Inv {
    type Output;

    fn inv(&self) -> Self::Output;
}

pub trait Scalar {
    // iterate bits starting with most significant bits
    fn iter_bits_msb(&self) -> impl BitsIterator;
}

pub trait Semigroup: Clone {
    type Elem: Clone + PartialEq + Eq; // TODO check for object validity in the group

    fn op(&self, lhs: &Self::Elem, rhs: &Self::Elem) -> Self::Elem;
}
pub trait Monoid: Semigroup {
    fn identity(&self) -> Self::Elem;
}

pub trait Group: Monoid {
    fn inverse(&self, a: &Self::Elem) -> Self::Elem;
}

/// (R, +, 0): always an abelian group.
#[derive(Clone, Copy)]
pub struct Additive<'a, R>(pub &'a R);

/// (R, *, 1): only a monoid, since 0 (and other non-units) have no inverse.
#[derive(Clone, Copy)]
pub struct Multiplicative<'a, R>(pub &'a R);

/// A Commutative ring is its additive group (`Self: Group`, giving `Add`/`Sub`) plus a
/// multiplicative monoid (giving `Mul`).
pub trait Ring: Group {
    type Multiplicative<'a>: Monoid<Elem = Self::Elem>
    where
        Self: 'a;

    fn multiplicative(&self) -> Self::Multiplicative<'_>;
}

/// A ring where every non-zero element is invertible (gives `Div`).
pub trait Field: Ring
{
    /// None exactly when `a` is zero.
    fn inv(&self, a: &Self::Elem) -> Option<Self::Elem>;
}

// Auto implement Field for a Ring if its multiplicative monoid is a group
impl<T> Field for T
    where 
        T: Ring,
        for<'a> T::Multiplicative<'a>: Group,
{
    fn inv(&self, a: &Self::Elem) -> Option<Self::Elem> {
        if a == &self.identity() { // + identity
            None
        } else {
            Some(self.multiplicative().inverse(a))
        }
    }
}

pub trait Modular: Monoid {
    fn modulus(&self) -> &BigNum; // Modulus is always in Z*
}

// computes P * P * ... (k times) ... * P
// with multiply then add technique
pub fn group_scalar_pow<S, M>(m: &M, k: &S, p: &M::Elem) -> M::Elem
where
    S: Scalar,
    M: Monoid,
{
    let iter = k.iter_bits_msb();
    let mut q = m.identity();

    for bit in iter {
        q = m.op(&q, &q);

        // not constant time
        if bit {
            q = m.op(&q, p)
        }
    }

    q
}

#[cfg(test)]
#[path = "maths_tests.rs"]
mod tests;

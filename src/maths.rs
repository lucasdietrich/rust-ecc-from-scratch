use std::fmt::Display;

use crate::{bits::BitsIterator};

pub trait GroupElem: Sized {
    const ZERO: Self;

    fn op(&self, rhs: &Self) -> Self;
}

pub trait Scalar {
    // iterate bits starting with most significant bits
    fn iter_bits_msb(&self) -> impl BitsIterator;
}

// computes P * P * ... (k times) ... * P
// with multiply then add technique
pub fn group_scalar_pow1<S, E>(k: &S, p: &E) -> E
where
    S: Scalar,
    E: GroupElem,
{
    let iter = k.iter_bits_msb();
    let mut q = E::ZERO;

    for bit in iter {
        q = q.op(&q);

        // not constant time
        if bit {
            q = q.op(p)
        }
    }

    q
}

pub trait Semigroup {
    type Elem;
    
    fn op(&self, a: &Self::Elem, b: &Self::Elem) -> Self::Elem;
}
pub trait Monoid: Semigroup {
    fn get_identity(&self) -> Self::Elem;
}
pub trait Group: Monoid {
    fn inverse(&self, a: &Self::Elem) -> Self::Elem;
}


// computes P * P * ... (k times) ... * P
// with multiply then add technique
pub fn group_scalar_pow<S, M>(m: &M, k: &S, p: &M::Elem) -> M::Elem
where
    S: Scalar,
    M: Monoid,
{
    let iter = k.iter_bits_msb();
    let mut q  = m.get_identity();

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

use std::ops::{Add, Sub};

use crate::{bits::BitsIterator};

pub trait Scalar {
    // iterate bits starting with most significant bits
    fn iter_bits_msb(&self) -> impl BitsIterator;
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

// pub trait Field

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

// pub trait Arith {
//     type E:
//         Add<Self::E, Output = Self::E>
//         + Sub<Self::E, Output = Self::E>;
//         +
// }


#[cfg(test)]
#[path = "maths_tests.rs"]
mod tests;

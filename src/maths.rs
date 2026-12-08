use crate::bits::BitsIterator;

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
pub fn group_scalar_pow<S, E>(k: &S, p: &E) -> E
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


#[cfg(test)]
#[path = "maths_tests.rs"]
mod tests;

use crate::bits::BitsIterator;

pub trait GroupElem: Sized {
    const ZERO: Self;

    fn op(&self, rhs: &Self) -> Self;
}

pub trait Scalar {
    fn iter_bits_big(&self) -> impl BitsIterator;
}

pub fn group_scalar_pow<S, E>(k: &S, p: &E) -> E
    where
        S: Scalar,
        E: GroupElem
{
    let iter = k.iter_bits_big();
    let mut m = E::ZERO;

    for bit in iter {
        m = m.op(&m);

        // not constant time
        if bit {
            m = m.op(p)
        }
    }

    m
}
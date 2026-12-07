use std::{fmt::Display, iter::zip, ops::{Add, Div, Rem}};

use rand::RngExt;

use crate::bits::BitsIterator;

pub type Bn = BigNum;

pub const LIMB_SIZE_BITS: usize = size_of::<u64>() * 8;

pub struct BigNum {
    limbs: Vec<u64>, // lsb first (msb is non-zero)
}

impl BigNum {
    pub fn zero() -> BigNum {
        BigNum::zero_with_capacity(0)
    }

    pub fn zero_with_capacity(prealloc_bits: usize) -> BigNum {
        BigNum {
            limbs: Vec::with_capacity(prealloc_bits.div_ceil(LIMB_SIZE_BITS)),
        }
    }

    pub fn random(rng: &mut impl rand::Rng, bits: usize) -> BigNum {
        let mut limbs = vec![0u64; bits.div_ceil(LIMB_SIZE_BITS)];
        rng.fill(&mut limbs[..]);

        // Drop the excess high bits of the top limb.
        let extra = limbs.len() * LIMB_SIZE_BITS - bits;
        if let Some(top) = limbs.last_mut() {
            *top >>= extra;
        }

        // Normalize: no trailing zero limbs.
        while limbs.last() == Some(&0) {
            limbs.pop();
        }
        BigNum::new_from_raw(limbs)
    }

    pub fn new_from_raw(mut limbs: Vec<u64>) -> BigNum {
        while limbs.last() == Some(&0) {
            limbs.pop();
        }

        BigNum { limbs }
    }

    // length in term of limbs
    pub fn len(&self) -> usize {
        self.limbs.len()
    }

    // effective size of the number in bits
    pub fn bits(&self) -> usize {
        // msb limb is non-zero
        self.limbs.last().map_or(0, |top| {
            self.limbs.len() * LIMB_SIZE_BITS - top.leading_zeros() as usize
        })
    }

    pub fn capacity_bits(&self) -> usize {
        self.limbs.capacity() * LIMB_SIZE_BITS
    }

    pub fn bits_iter(&self) -> BigNumBitsIter<'_> {
        BigNumBitsIter::new(self)
    }
}

impl Add<&BigNum> for &BigNum {
    type Output = BigNum;

    fn add(self, rhs: &BigNum) -> Self::Output {
        let (big, small) = match self.len() > rhs.len() {
            true => (self, rhs),
            false => (rhs, self),
        };

        let mut carry = false;
        let mut sum;

        let mut s = BigNum::zero_with_capacity(rhs.bits() + 1);
        for (l, r) in zip(big.limbs.iter(), small.limbs.iter()) {
            (sum, carry) = l.carrying_add(*r, carry);
            s.limbs.push(sum);
        }

        for i in small.len()..big.len() {
            (sum, carry) = big.limbs[i].carrying_add(0, carry);
            s.limbs.push(sum);
        }

        if carry {
            s.limbs.push(1);
        }

        s
    }
}

impl Display for BigNum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{} / {}]: ", self.bits(), self.capacity_bits())?;
        for l in &self.limbs {
            write!(f, "{0:08x} ", l)?;
        }
        Ok(())
    }
}


pub struct BigNumBitsIter<'a> {
    bn: &'a BigNum,
    front: usize,
    back: usize,
}

impl BigNumBitsIter<'_> {
    fn new(bn: &BigNum) -> BigNumBitsIter<'_>{
        BigNumBitsIter {
            bn,
            front: 0,
            back: bn.bits()
        }
    }

    fn bit(&self, n: usize) -> bool {
        let limb = n.div(LIMB_SIZE_BITS);
        let rem = n.rem(LIMB_SIZE_BITS);
        let limb = self.bn.limbs[limb];
        ((limb >> rem) & 1) != 0
    }
}

impl Iterator for BigNumBitsIter<'_> {
    type Item = bool;

    fn next(&mut self) -> Option<Self::Item> {
        if self.front == self.back {
            return None;
        }
        self.front += 1;
        Some(self.bit(self.front - 1))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.back - self.front;
        (n, Some(n))
    }
}

impl ExactSizeIterator for BigNumBitsIter<'_> { }

impl DoubleEndedIterator for BigNumBitsIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front == self.back {
            return None
        }

        self.back -= 1;
        Some(self.bit(self.back))
    }
}

#[cfg(test)]
#[path = "bn_tests.rs"]
mod tests;

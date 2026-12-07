use std::{
    fmt::Display,
    iter::zip,
    ops::{Add, Div, Mul, Rem},
};

use rand::RngExt;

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

// impl ~
// impl -
// impl Rem
// impl >>
// impl <<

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

impl Mul<&BigNum> for &BigNum {
    type Output = BigNum;

    fn mul(self, rhs: &BigNum) -> Self::Output {
        let (big, small) = match self.len() > rhs.len() {
            true => (self, rhs),
            false => (rhs, self),
        };

        fn one_limb_mult(bn: &BigNum, k: u64, kn: usize) -> BigNum {
            let capacity = bn.bits() + LIMB_SIZE_BITS * kn + 1;

            let mut m = BigNum::zero_with_capacity(capacity);

            let mut mul;
            let mut carry = 0;

            for _ in 0..kn {
                m.limbs.push(0);
            }

            for l in bn.limbs.iter() {
                (mul, carry) = l.carrying_mul(k, carry);
                m.limbs.push(mul);
            }

            if carry != 0 {
                m.limbs.push(carry);
            }

            m
        }

        let capacity = big.bits() + small.bits() + 1;

        let mut m = BigNum::zero_with_capacity(capacity);
        for (kn, k) in small.limbs.iter().enumerate() {
            let partial_mul = one_limb_mult(&big, *k, kn);
            m = m.add(&partial_mul);
        }

        m
    }
}

impl Display for BigNum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let bits = self.bits();
        write!(f, "[{} / {}]:\t", bits, self.capacity_bits())?;
        for (i, b) in self.bits_iter().rev().enumerate() {
            if i != 0 && (bits - i) % 8 == 0 {
                f.write_str(" ")?;
            }
            f.write_str(if b { "1" } else { "0" })?;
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
    fn new(bn: &BigNum) -> BigNumBitsIter<'_> {
        BigNumBitsIter {
            bn,
            front: 0,
            back: bn.bits(),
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

impl ExactSizeIterator for BigNumBitsIter<'_> {}

impl DoubleEndedIterator for BigNumBitsIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front == self.back {
            return None;
        }

        self.back -= 1;
        Some(self.bit(self.back))
    }
}

#[cfg(test)]
#[path = "bn_tests.rs"]
mod tests;

use std::{fmt::Display, iter::zip, ops::Add};

pub type Bn = BigNum;

pub const LIMB_SIZE_BITS: usize = size_of::<u64>() * 8;

pub struct BigNum {
    limbs: Vec<u64>, // lsb first (msb is non-zero)
}

impl BigNum {
    pub fn zero(prealloc_bits: usize) -> BigNum {
        BigNum { limbs: Vec::with_capacity(prealloc_bits.div_ceil(LIMB_SIZE_BITS)) }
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
}

impl Add<&BigNum> for &BigNum {
    type Output = BigNum;

    fn add(self, rhs: &BigNum) -> Self::Output {
        let (big, small) = match self.len() > rhs.len() {
            true => (self, rhs),
            false => (rhs, self)
        };

        let mut carry = false;
        let mut sum;

        let mut s = BigNum::zero(rhs.bits() + 1);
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

#[cfg(test)]
#[path = "bn_tests.rs"]
mod tests;

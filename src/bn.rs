use std::{
    cmp::Ordering,
    fmt::{Debug, Display, LowerHex, UpperHex},
    io,
    iter::{Rev, zip},
    ops::{Add, Div, Mul, Rem, Shl, Shr, Sub},
    str::FromStr,
};

use rand::RngExt;

use crate::{
    bits::BitsIterator,
    maths::{Monoid, Scalar, Semigroup, group_scalar_pow},
    random::get_random_bytes,
};

pub type Bn = BigNum;

pub enum Radix {
    Bin,
    Oct,
    Dec,
    Hex,
}

#[derive(Debug)]
pub struct UnsupportedBase;

pub const LIMB_SIZE_BITS: usize = size_of::<u64>() * 8;

// naive bignum implementation
#[derive(Clone, PartialEq, Eq)]
pub struct BigNum {
    limbs: Vec<u64>, // lsb first (msb is non-zero)
}

impl BigNum {
    pub fn zero() -> BigNum {
        BigNum::zero_with_capacity(0)
    }

    pub fn one() -> BigNum {
        BigNum::new(vec![1])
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

        BigNum::new(limbs)
    }

    pub fn new(limbs: Vec<u64>) -> BigNum {
        let mut bn = BigNum { limbs };

        bn.normalize();

        bn
    }

    // Read from bytes with same endiannes (least significant byte first)
    pub fn from_bytes(array: impl AsRef<[u8]>) -> BigNum {
        BigNum::new(
            array
                .as_ref()
                .chunks_exact(8)
                .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
                .collect(),
        )
    }

    pub fn is_zero(&self) -> bool {
        self.bits() == 0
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

    pub fn bits_iter_lsb(&self) -> BigNumLsbBitsIter<'_> {
        BigNumLsbBitsIter::new(self)
    }

    pub fn bits_iter_msb(&self) -> Rev<BigNumLsbBitsIter<'_>> {
        BigNumLsbBitsIter::new(self).rev()
    }

    fn normalize(&mut self) {
        // Normalize: no trailing zero limbs.
        while self.limbs.last() == Some(&0) {
            self.limbs.pop();
        }
    }

    pub fn clear(&mut self) {
        self.limbs.clear();
    }

    pub fn bit(&self, bit: usize) -> bool {
        let limb = bit / LIMB_SIZE_BITS;
        let offset = bit % LIMB_SIZE_BITS;

        self.limbs.get(limb).is_some_and(|l| (l >> offset) & 1 != 0)
    }

    pub fn set_bit(&mut self, bit: usize, value: bool) {
        let limb = bit / LIMB_SIZE_BITS;
        let offset = bit % LIMB_SIZE_BITS;

        if let Some(l) = self.limbs.get_mut(limb) {
            *l = (*l & !(1u64 << offset)) | ((value as u64) << offset);

            self.normalize(); // clearing the top bit may leave zero limbs
        } else if value {
            self.limbs.resize(limb + 1, 0);
            self.limbs[limb] = 1u64 << offset;
        }
    }

    // prefer an optimized approach for power for 2 (e.g. 8, 16)
    pub fn to_base(&self, base: u64, prefix: bool) -> Result<String, UnsupportedBase> {
        if base == 2 {
            return Ok(self.to_bin_repr(prefix, false));
        }

        let prefix_str = match base {
            8 => "0o",
            10 => "",
            16 => "0x",
            _ => return Err(UnsupportedBase),
        };

        let mut digits: Vec<u8> = Vec::new();

        if self.is_zero() {
            digits.push(b'0');
        } else {
            const DIGITS: &[u8; 16] = b"0123456789abcdef";

            let base: BigNum = base.into();
            let mut q = self.clone();
            let mut r;
            while !q.is_zero() {
                (q, r) = q.divrem(&base);
                let digit_value = *r.limbs.get(0).unwrap_or(&0);
                digits.push(DIGITS[digit_value as usize]);
            }
        }

        let mut string = String::with_capacity(prefix_str.len() + digits.len());
        if prefix {
            string.push_str(prefix_str);
        }
        string.extend(digits.iter().rev().map(|c| *c as char));

        Ok(string)
    }

    pub fn to_bin_repr(
        &self,
        prefix: bool,
        /* align_right: bool, */ group_by_byte: bool,
    ) -> String {
        let mut string = String::new();
        if prefix {
            string.push_str("0b");
        }
        for (i, b) in self.bits_iter_lsb().enumerate().rev() {
            if group_by_byte && i != 0 && i % 8 == 0 {
                string.push(' ');
            }
            let digit = b as u8 + b'0';
            string.push(digit as char);
        }
        string
    }

    pub fn to_dec(&self) -> String {
        self.to_base(10, false).unwrap()
    }

    pub fn to_hex(&self) -> String {
        self.to_base(16, true).unwrap()
    }
}

#[derive(Debug)]
pub struct DigitParsingError(char, u64);

impl Display for DigitParsingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "failed to parse char '{}' in base {}", self.0, self.1)
    }
}

impl FromStr for BigNum {
    type Err = DigitParsingError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (s, base) = match s.get(0..2) {
            Some("0b") => (&s[2..], 2),
            Some("0x") => (&s[2..], 16),
            Some("0o") => (&s[2..], 8),
            _ => (s, 10),
        };

        let digit_value = |c: char| {
            if '0' <= c && c <= '9' {
                Some(c as u64 - '0' as u64)
            } else if 'a' <= c && c <= 'f' {
                Some(c as u64 - 'a' as u64 + 10)
            } else if 'A' <= c && c <= 'F' {
                Some(c as u64 - 'A' as u64 + 10)
            } else {
                None
            }
        };

        let mut bn = BigNum::zero();
        for chr in s.chars() {
            bn = &bn * base;
            let digit = digit_value(chr)
                .filter(|digit| *digit < base)
                .ok_or(DigitParsingError(chr, base))?;
            bn = &bn + digit;
        }

        Ok(bn)
    }
}

impl<T: AsRef<BigNum>> Sub<T> for &BigNum {
    type Output = BigNum;

    // complexity: time O(n) space m
    fn sub(self, rhs: T) -> Self::Output {
        let rhs = rhs.as_ref();
        if rhs.bits() > self.bits() {
            panic!("cannot subtract with a bigger bignum");
        }

        let mut borrow = false;
        let mut sub;

        let mut s = BigNum::zero_with_capacity(rhs.bits());
        for (l, r) in zip(self.limbs.iter(), rhs.limbs.iter()) {
            (sub, borrow) = l.borrowing_sub(*r, borrow);
            s.limbs.push(sub);
        }

        for i in rhs.len()..self.len() {
            (sub, borrow) = self.limbs[i].borrowing_sub(0, borrow);
            s.limbs.push(sub);
        }

        if borrow {
            panic!("cannot subtract with a bigger bignum");
        }

        s.normalize();
        s
    }
}

impl<T: AsRef<BigNum>> Add<T> for &BigNum {
    type Output = BigNum;

    // complexity: time O(n) space max(n + m)
    fn add(self, rhs: T) -> Self::Output {
        let rhs = rhs.as_ref();
        let (big, small) = match self.len() > rhs.len() {
            true => (self, rhs),
            false => (rhs, self),
        };

        let mut carry = false;
        let mut sum;

        let mut s = BigNum::zero_with_capacity(big.bits() + 1);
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

impl<T: AsRef<BigNum>> Mul<T> for &BigNum {
    type Output = BigNum;

    // time O(n²) space n
    fn mul(self, rhs: T) -> Self::Output {
        let rhs = rhs.as_ref();
        let (big, small) = match self.len() > rhs.len() {
            true => (self, rhs),
            false => (rhs, self),
        };

        // todo avoid intermediate allocation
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
            let partial_mul = one_limb_mult(big, *k, kn);
            m = m.add(partial_mul);
        }

        m
    }
}

impl BigNum {
    // O(n²) ?
    pub fn divrem<T: AsRef<BigNum>>(&self, rhs: T) -> (BigNum, BigNum) {
        let (n, d) = (self, rhs.as_ref());
        if d.bits() > n.bits() {
            return (0u64.into(), n.clone());
        } else if d.is_zero() {
            panic!("diving by 0 :o");
        }

        let mut q: BigNum = 0.into();
        let mut r: BigNum = 0.into();

        for i in (0..n.bits()).rev() {
            r = r << 1;
            if n.bit(i) {
                r.set_bit(0, true);
            }
            if r >= *d {
                r = &r - d; // TODO could be optimized with r -= q
                q.set_bit(i, true);
            }
        }

        (q, r)
    }
}

impl<T: AsRef<BigNum>> Div<T> for &BigNum {
    type Output = BigNum;

    fn div(self, rhs: T) -> Self::Output {
        self.divrem(rhs).0
    }
}

impl<T: AsRef<BigNum>> Rem<T> for &BigNum {
    type Output = BigNum;

    fn rem(self, rhs: T) -> Self::Output {
        self.divrem(rhs).1
    }
}

impl Shr<usize> for BigNum {
    type Output = BigNum;

    // time O(n)
    fn shr(mut self, rhs: usize) -> Self::Output {
        if rhs >= self.bits() {
            self.clear();
            return self;
        }

        let limbs_shift = rhs / LIMB_SIZE_BITS;
        let bits_shift = rhs % LIMB_SIZE_BITS;

        // todo optimize passes: 1 pass
        self.limbs.drain(0..limbs_shift);

        if bits_shift != 0 {
            // second pass
            self.limbs.iter_mut().rev().fold(0, |high_bits, l| {
                let new_hb = *l << (LIMB_SIZE_BITS - bits_shift);
                *l = high_bits | (*l >> bits_shift);
                new_hb
            });
        }

        self.normalize();
        self
    }
}

// try to avoid allocating
impl Shl<usize> for BigNum {
    type Output = BigNum;

    // time O(n)
    fn shl(self, rhs: usize) -> Self::Output {
        if self.is_zero() {
            return self;
        }

        let limbs_shift = rhs / LIMB_SIZE_BITS;
        let bits_shift = rhs % LIMB_SIZE_BITS;

        let mut out = BigNum::zero_with_capacity(self.capacity_bits() + rhs);
        out.limbs.resize(limbs_shift, 0);

        if bits_shift != 0 {
            let mut low_bits = 0;
            for l in self.limbs {
                let new = l << bits_shift | low_bits;
                out.limbs.push(new);
                low_bits = l >> (LIMB_SIZE_BITS - bits_shift);
            }
            if low_bits != 0 {
                out.limbs.push(low_bits);
            }
        } else {
            out.limbs.extend(self.limbs);
        }

        out
    }
}

impl Ord for BigNum {
    fn cmp(&self, other: &Self) -> Ordering {
        self.limbs
            .len()
            .cmp(&other.limbs.len())
            .then_with(|| self.limbs.iter().rev().cmp(other.limbs.iter().rev()))
    }
}

impl PartialOrd for BigNum {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Debug for BigNum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("bn")
            .field("bits", &self.bits())
            .field("capacity", &self.capacity_bits())
            .field("limbs", &self.limbs)
            .field("bin", &self.to_bin_repr(true, false))
            .finish()
    }
}

impl Display for BigNum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_dec())
    }
}

impl LowerHex for BigNum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

pub struct BigNumLsbBitsIter<'a> {
    bn: &'a BigNum,
    front: usize,
    back: usize,
}

impl BigNumLsbBitsIter<'_> {
    fn new(bn: &BigNum) -> BigNumLsbBitsIter<'_> {
        BigNumLsbBitsIter {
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

impl Iterator for BigNumLsbBitsIter<'_> {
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

impl ExactSizeIterator for BigNumLsbBitsIter<'_> {}

impl DoubleEndedIterator for BigNumLsbBitsIter<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if self.front == self.back {
            return None;
        }

        self.back -= 1;
        Some(self.bit(self.back))
    }
}

impl Scalar for BigNum {
    fn iter_bits_msb(&self) -> impl BitsIterator {
        self.bits_iter_msb()
    }
}

#[derive(Clone)]
pub struct ZMulGroup;

impl ZMulGroup {
    pub fn pow<S: Scalar>(base: impl Into<BigNum>, power: &S) -> BigNum {
        group_scalar_pow(&ZMulGroup, power, base)
    }
}

impl Semigroup for ZMulGroup {
    type Elem = BigNum;

    fn op(&self, lhs: &Self::Elem, rhs: &Self::Elem) -> Self::Elem {
        lhs * rhs
    }
}

impl Monoid for ZMulGroup {
    fn identity(&self) -> Self::Elem {
        BigNum::one()
    }
}

impl AsRef<BigNum> for BigNum {
    fn as_ref(&self) -> &BigNum {
        self
    }
}

impl From<&BigNum> for BigNum {
    fn from(value: &BigNum) -> Self {
        value.clone()
    }
}

#[cfg(test)]
#[path = "bn_tests.rs"]
mod tests;

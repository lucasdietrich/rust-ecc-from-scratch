use std::{fmt::Display, str::FromStr};

use crate::{bn::{BigNum, Bn}, elem::Elem, geometry::Point, groups::fp::FpGroup, weierstrass::Weierstrass};

#[derive(Debug)]
pub struct GeneratorNotOnCurve;

pub struct EcParam {
    name: &'static str,
    // prime: BigNum,
    group: FpGroup,
    a: BigNum,
    b: BigNum,
    gx: BigNum,
    gy: BigNum,
}

impl Display for EcParam {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "[{}]", self.name)?;
        writeln!(f, "prime:\t{}", self.group.prime)?;
        writeln!(f, "a:\t{}", self.a)?;
        writeln!(f, "a:\t{}", self.b)?;
        writeln!(f, "Gx:\t{}", self.gx)?;
        writeln!(f, "Gy:\t{}", self.gy)
    }
}

impl EcParam {
    // https://std.neuromancer.sk/nist/P-256
    pub fn secp256r1() -> EcParam {
        let prime = Bn::from_str("0xffffffff00000001000000000000000000000000ffffffffffffffffffffffff").unwrap(); // ²⁵⁶ - 2²²⁴ + 2¹⁹² + 2⁹⁶ - 1
        let a = Bn::from_str("0xffffffff00000001000000000000000000000000fffffffffffffffffffffffc").unwrap(); // p - 3
        let b = Bn::from_str("0x5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b").unwrap();
        let gx = Bn::from_str("0x6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296").unwrap();
        let gy = Bn::from_str("0x4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5").unwrap();

        let group = FpGroup::new_unchecked(prime);

        let ecparam = EcParam { name: "secp256r1", group, a, b, gx, gy };
        debug_assert!(ecparam.check_integrity().is_ok());
        ecparam
    }

    pub fn check_integrity(&self) -> Result<(), GeneratorNotOnCurve>  {
        if self.weierstrass().contains(self.generator()) {
            Ok(())
        } else {
            Err(GeneratorNotOnCurve)
        }
    }

    pub fn generator(&self) -> Point<'_> {
        Point(&self.gx, &self.gy)
    }

    pub fn weierstrass(&self) -> Weierstrass<'_> {
        Weierstrass::new(&self.group, self.a.clone(), self.b.clone())
    }
}
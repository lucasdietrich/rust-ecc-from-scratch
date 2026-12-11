use std::{fmt::Display, str::FromStr};

use crate::{
    bn::{BigNum, Bn},
    geometry::GroupPoint,
    groups::{ec::Ec, fp::FpGroup},
    weierstrass::Weierstrass,
};

#[derive(Debug)]
pub struct GeneratorNotOnCurve;

pub struct EcParam {
    name: &'static str,
    base_field: FpGroup,
    a: BigNum,  // curve coeff x¹
    b: BigNum,  // curve coeff x⁰
    gx: BigNum, // generator x
    gy: BigNum, // generator y
    scalar_field: FpGroup,
}

impl Display for EcParam {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "[{}]", self.name)?;
        writeln!(f, "prime:\t{}", self.base_field.prime)?;
        writeln!(f, "a:\t{}", self.a)?;
        writeln!(f, "a:\t{}", self.b)?;
        writeln!(f, "Gx:\t{}", self.gx)?;
        writeln!(f, "Gy:\t{}", self.gy)
    }
}

impl EcParam {
    // https://std.neuromancer.sk/nist/P-256
    pub fn secp256r1() -> EcParam {
        let prime =
            Bn::from_str("0xffffffff00000001000000000000000000000000ffffffffffffffffffffffff")
                .unwrap(); // ²⁵⁶ - 2²²⁴ + 2¹⁹² + 2⁹⁶ - 1
        let a = Bn::from_str("0xffffffff00000001000000000000000000000000fffffffffffffffffffffffc")
            .unwrap(); // p - 3
        let b = Bn::from_str("0x5ac635d8aa3a93e7b3ebbd55769886bc651d06b0cc53b0f63bce3c3e27d2604b")
            .unwrap();
        let gx = Bn::from_str("0x6b17d1f2e12c4247f8bce6e563a440f277037d812deb33a0f4a13945d898c296")
            .unwrap();
        let gy = Bn::from_str("0x4fe342e2fe1a7f9b8ee7eb4a7c0f9e162bce33576b315ececbb6406837bf51f5")
            .unwrap();
        let n = Bn::from_str("0xffffffff00000000ffffffffffffffffbce6faada7179e84f3b9cac2fc632551")
            .unwrap();

        let base_field = FpGroup::new_unchecked(prime);
        let scalar_field = FpGroup::new_unchecked(n);

        let ecparam = EcParam {
            name: "secp256r1",
            base_field,
            a,
            b,
            gx,
            gy,
            scalar_field,
        };
        debug_assert!(ecparam.check_integrity().is_ok());
        ecparam
    }
    
    // RFC 6979, appendix A.2.5 (P-256):
    // d  = C9AFA9D845BA75166B5C215767B1D6934E50C3DB36E89B127B8A622B120F6721
    // Ux = 60FED4BA255A9D31C961EB74C6356D68C049B8923B61FA6CE669622E60F29FB6
    // Uy = 7903FE1008B8BC99A41AE9E95628BC64F2F1B20C2D7E9F5177A3C294D4462299
    pub fn secp256r1_reference_test(&self) -> (BigNum, GroupPoint<'_, FpGroup>) {
        let d =
            BigNum::from_str("0xC9AFA9D845BA75166B5C215767B1D6934E50C3DB36E89B127B8A622B120F6721")
                .unwrap();
        let ux =
            BigNum::from_str("0x60FED4BA255A9D31C961EB74C6356D68C049B8923B61FA6CE669622E60F29FB6")
                .unwrap();
        let uy =
            BigNum::from_str("0x7903FE1008B8BC99A41AE9E95628BC64F2F1B20C2D7E9F5177A3C294D4462299")
                .unwrap();

        (d, GroupPoint::new(&self.base_field, ux, uy))
    }

    // https://std.neuromancer.sk/secg/secp521r1
    pub fn secp521r1() -> EcParam {
        let prime = Bn::from_str("0x01ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff").unwrap();
        let a = Bn::from_str("0x01fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffc")
            .unwrap(); // p - 3
        let b = Bn::from_str("0x0051953eb9618e1c9a1f929a21a0b68540eea2da725b99b315f3b8b489918ef109e156193951ec7e937b1652c0bd3bb1bf073573df883d2c34f1ef451fd46b503f00")
            .unwrap();
        let gx = Bn::from_str("0x00c6858e06b70404e9cd9e3ecb662395b4429c648139053fb521f828af606b4d3dbaa14b5e77efe75928fe1dc127a2ffa8de3348b3c1856a429bf97e7e31c2e5bd66")
            .unwrap();
        let gy = Bn::from_str("0x011839296a789a3bc0045c8a5fb42c7d1bd998f54449579b446817afbd17273e662c97ee72995ef42640c550b9013fad0761353c7086a272c24088be94769fd16650")
            .unwrap();
        let n = Bn::from_str("0x01fffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffa51868783bf2f966b7fcc0148f709a5d03bb5c9b8899c47aebb6fb71e91386409").unwrap();

        let base_field = FpGroup::new_unchecked(prime);
        let scalar_field = FpGroup::new_unchecked(n);

        let ecparam = EcParam {
            name: "secp521r1",
            base_field,
            a,
            b,
            gx,
            gy,
            scalar_field,
        };
        debug_assert!(ecparam.check_integrity().is_ok());
        ecparam
    }

    pub fn check_integrity(&self) -> Result<(), GeneratorNotOnCurve> {
        if self.weierstrass().contains(self.generator()) {
            Ok(())
        } else {
            Err(GeneratorNotOnCurve)
        }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    // get Fp = Z/pZ group (for x, y coords)
    pub fn base_field(&self) -> &FpGroup {
        &self.base_field
    }

    // get E(Fp)
    pub fn ecgroup(&self) -> Ec<'_> {
        Ec::new(self)
    }

    pub fn generator(&self) -> GroupPoint<'_, FpGroup> {
        GroupPoint::new(&self.base_field(), self.gx.clone(), self.gy.clone())
    }

    // get Fp = Z/nZ group (where private key live)
    pub fn scalar_field(&self) -> &FpGroup {
        &self.scalar_field
    }

    // group generator order such as n.G = 0
    pub fn n(&self) -> &BigNum {
        &self.scalar_field.prime
    }

    pub fn weierstrass(&self) -> Weierstrass<'_> {
        Weierstrass::new(&self.base_field, self.a.clone(), self.b.clone())
    }
}

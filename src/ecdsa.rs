use crate::{
    bn::BigNum, curves::EcParam, elem::Elem, geometry::{GroupPoint, Point}, groups::fp::FpGroup, maths::{Inv, Semigroup, group_scalar_pow},
};

pub struct EcDSA<'a> {
    ecparam: &'a EcParam,
}

impl<'a> EcDSA<'a> {
    pub fn new(ecparam: &'a EcParam) -> EcDSA<'a> {
        EcDSA { ecparam }
    }
}

// the used nonce led to have Rx = 0 or s = 0 (need to regenerate a new nonce)
#[derive(Debug)]
pub struct NonceAgain;

impl<'a> EcDSA<'a> {
    // compute (R, s) as:
    //  R = kG
    //  r = R_x [mod n]
    //  s = k⁻¹(r + ed) [mod n]$
    // return (r, s)
    //
    // d: private key
    // e: message
    // k: nonce
    pub fn sign(
        &self,
        d: impl AsRef<BigNum>, // private key
        e: impl AsRef<BigNum>, // message to sign
        k: impl AsRef<BigNum>, // nonce
    ) -> Result<(Elem<'a, FpGroup>, Elem<'a, FpGroup>), NonceAgain> {
        let scalar_group = self.ecparam.scalar_field(); // Z/nZ
        let ec_group = &self.ecparam.ecgroup(); // EC(Z/pZ)

        let d = Elem::new(d.as_ref(), scalar_group);
        let e = Elem::new(e.as_ref(), scalar_group);
        let k = Elem::new(k.as_ref(), scalar_group);

        // R = (R_x, R_y) = k G
        let rg = group_scalar_pow(ec_group, k.inner(), self.ecparam.generator());

        // r = R_x [mod n]
        let r_x = Elem::new(rg.x().inner() % &scalar_group.prime, scalar_group);
        if r_x.is_zero() {
            return Err(NonceAgain);
        }

        // signature s = k⁻¹(e + rd) [mod n]
        let s = k.inv() * (e + &r_x * d);
        if s.is_zero() {
            return Err(NonceAgain);
        }

        Ok((r_x, s))
    }

    pub fn verify(
        &self,
        a: GroupPoint<'a, FpGroup>, // public key
        e: impl AsRef<BigNum>,      // message to verify
        (r, s): (Elem<'a, FpGroup>, Elem<'a, FpGroup>),
    ) -> bool {
        let scalar_group = self.ecparam.scalar_field(); // Z/nZ
        let ec_group = &self.ecparam.ecgroup(); // EC(Z/pZ)
        let g = self.ecparam.generator();

        let e = Elem::new(e.as_ref(), scalar_group);

        // compute w = s⁻¹ [n]
        let w = s.inv();

        // compute u1 = e.w [mod n]
        let u1 = e * &w;

        // compute u2 = r.w [mod n] = (Rx.w) [mod n]
        let u2 = &r * w;

        // compute X = u1.G + u2.A
        let u1g = group_scalar_pow(ec_group, &u1, g); // u1.G
        let u2a = group_scalar_pow(ec_group, &u2, a); // u2.A
        let x = ec_group.op(&u1g, &u2a);
        
        // reject point at infinity
        if x == ec_group.infinity() {
            return false;
        }

        // accept if Xx == r [mod n]
        let x = Elem::new(x.x().inner(), scalar_group);
        x == r
    }
}

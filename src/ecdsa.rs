use crate::{
    elem::Elem,
    geometry::GroupPoint,
    groups::{ec::EcGroup, fp::FpGroup},
    maths::group_scalar_pow,
};

pub struct EcDSA<'a> {
    ec: &'a EcGroup<'a>,
}

impl<'a> EcDSA<'a> {
    pub fn new(ec: &'a EcGroup<'a>) -> EcDSA<'a> {
        EcDSA { ec }
    }
}

impl<'a> EcDSA<'a> {
    // compute (R, s) as:
    //  R = rG
    //  s = r + ed [mod p]
    pub fn sign(
        &self,
        d: Elem<'a, FpGroup>, // private key
        e: Elem<'a, FpGroup>, // message to sign
        r: Elem<'a, FpGroup>, // nonce
    ) -> (GroupPoint<'a, FpGroup>, Elem<'a, FpGroup>) {
        let rg = group_scalar_pow(self.ec, d.inner(), self.ec.generator().inner());
        let s = r + e * d;
        (rg, s)
    }

    pub fn verify(
        &self,
        dG: GroupPoint<'a, FpGroup>,
        e: Elem<'a, FpGroup>,
        (rG, s): (GroupPoint<'a, FpGroup>, Elem<'a, FpGroup>),
    ) -> bool {
        let sG = group_scalar_pow(self.ec, s.inner(), self.ec.generator().inner());
        let eA = group_scalar_pow(self.ec, e.inner(), dG);

        sG == rG + &eA
    }
}

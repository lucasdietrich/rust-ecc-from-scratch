use std::str::FromStr;

use crypto::{
    bn::{BigNum, Bn},
    curves::EcParam,
    ecdsa::{self, EcDSA},
    elem::Elem,
    geometry::Point,
    hash::sha256_to_bn,
    maths::group_scalar_pow,
};
use sha2::{Digest, Sha256};

fn main() {
    let ecparam = EcParam::secp256r1();
    // let ecparam = EcParam::secp521r1();
    println!("{}", ecparam);

    println!(
        "curve {} contains generator {}: {}",
        ecparam.name(),
        ecparam.generator(),
        ecparam.check_integrity().is_ok()
    );

    // d private key and expected public key
    let (d, a) = ecparam.secp256r1_reference_test();

    // sample message of RFC6979 A.1.2 
    let hash = sha256_to_bn("sample");

    println!("hash: {:x}", hash);

    let nonce = BigNum::from_str("0xA6E3C57DD01ABE90086538398355DD4C3B17AA873382B0F24D6129493D8AAD60").unwrap();
    // let nonce = ecparam.scalar_field().os_random().unwrap();
    println!("nonce: {:x}", nonce);

    let d = Elem::new(d, ecparam.scalar_field());
    let e = Elem::new(hash, ecparam.scalar_field());
    let r = Elem::new(nonce, ecparam.scalar_field());

    let ecdsa = EcDSA::new(&ecparam);

    let (r, s) = ecdsa.sign(d, &e, r).unwrap();

    println!("(r, s):\n\t{:x}\n\t{:x}", r.inner(), s.inner());

    let verify = ecdsa.verify(a, e, (r, s));
    println!("verify: {}", verify)
}

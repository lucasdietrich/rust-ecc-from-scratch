use std::str::FromStr;

use crypto::{bn::Bn, curves::EcParam, ecdsa::{self, EcDSA}, elem::Elem, geometry::Point, maths::group_scalar_pow};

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

    let ecgroup = ecparam.ecgroup();

    // d private key and expected public key
    let (d, expected_a) = ecparam.secp256r1_reference_test();

    // public key
    let a = group_scalar_pow(&ecgroup, &d, ecgroup.generator().inner());
    println!("a == expected a: {}", a == expected_a);

    println!(
        "public a: {} {}",
        a.x().inner().to_hex(),
        a.y().inner().to_hex()
    );

    let message = Bn::from_str("777").unwrap();
    let nonce = Bn::from_str("1").unwrap();

    let d = Elem::new(d, ecparam.fpgroup());
    let e = Elem::new(message, ecparam.fpgroup());
    let r = Elem::new(nonce, ecparam.fpgroup());

    let signer = EcDSA::new(&ecgroup);

    let (r, signature) = signer.sign(d, e, r);

    


}

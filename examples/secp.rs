use crypto::{curves::EcParam, geometry::Point, maths::group_scalar_pow};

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

    // calculate nG = 0
    let ng = group_scalar_pow(&ecgroup, ecparam.n(), ecgroup.generator().inner());
    println!("ng = {} = 0 ({})", ng, ng == ecgroup.infinity());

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
}

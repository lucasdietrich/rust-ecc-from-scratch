use crypto::curves::EcParam;

fn main() {
    let secp256r1 = EcParam::secp256r1();
    println!("{}", secp256r1);

    println!(
        "curve contains generator {}: {}",
        secp256r1.generator(),
        secp256r1.check_integrity().is_ok()
    );

    let secp521r1 = EcParam::secp521r1();
    println!("{}", secp521r1);

    println!(
        "curve contains generator {}: {}",
        secp521r1.generator(),
        secp521r1.check_integrity().is_ok()
    );

}

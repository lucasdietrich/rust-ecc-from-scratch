use crypto::curves::EcParam;

fn main() {
    let c = EcParam::secp256r1();
    println!("{}", c);

    println!("curve contains generator {}: {}", c.generator(), c.check_integrity().is_ok());
    
}
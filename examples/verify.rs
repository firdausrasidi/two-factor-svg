use totp_rs::{Builder, Secret};
use two_factor_svg::{new_secret, verify};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secret = new_secret();
    let totp = Builder::new()
        .with_secret(Secret::try_from_base32(&secret)?)
        .build()?;

    let code = totp.generate_current().to_string();

    println!("code: {code}");
    assert!(verify(&secret, &code)?);
    assert!(!verify(&secret, "abcdef")?);

    println!("verified");

    Ok(())
}

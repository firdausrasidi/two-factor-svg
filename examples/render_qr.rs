use two_factor_svg::{new_secret, provisioning_uri, qr_svg};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secret = new_secret();
    let uri = provisioning_uri(&secret, "Example App", "user@example.com")?;

    std::fs::write("qr.svg", qr_svg(&uri)?)?;

    println!("secret: {secret}");
    println!("wrote qr.svg - scan it with Google Authenticator, Authy, or any TOTP app");

    Ok(())
}

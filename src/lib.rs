//! TOTP two-factor helpers with SVG QR codes, independent of Laravel.
//!
//! Enrollment secrets stay in the caller's hands: this crate only generates
//! them, renders the provisioning QR, and verifies submitted codes.

use qrcode::QrCode;
use qrcode::render::svg;
use totp_rs::{Builder, Secret, Totp};

const DIGITS: u8 = 6;
const STEP_SECONDS: u64 = 30;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Secret(#[from] totp_rs::SecretParseError),
    #[error(transparent)]
    Totp(#[from] totp_rs::TotpError),
    #[error(transparent)]
    Qr(#[from] qrcode::types::QrError),
}

/// Generates a new base32 secret (160 bits) for an authenticator app.
pub fn new_secret() -> String {
    Secret::generate().to_base32()
}

/// Builds the `otpauth://` URI the authenticator app expects.
pub fn provisioning_uri(secret_base32: &str, issuer: &str, account: &str) -> Result<String, Error> {
    let totp = totp(secret_base32, Some(issuer), account)?;

    Ok(totp.to_url()?)
}

/// Renders any text (usually the provisioning URI) as a scalable SVG QR code.
pub fn qr_svg(text: &str) -> Result<String, Error> {
    let code = QrCode::new(text.as_bytes())?;

    Ok(code
        .render::<svg::Color>()
        .min_dimensions(240, 240)
        .dark_color(svg::Color("#111827"))
        .light_color(svg::Color("#ffffff"))
        .build())
}

/// Checks a submitted code against the secret, allowing the configured time skew.
pub fn verify(secret_base32: &str, code: &str) -> Result<bool, Error> {
    let totp = totp(secret_base32, None, "")?;

    Ok(totp.check_current(code.trim()).is_some())
}

fn totp(secret_base32: &str, issuer: Option<&str>, account: &str) -> Result<Totp, Error> {
    Ok(Builder::new()
        .with_secret(Secret::try_from_base32(secret_base32)?)
        .with_issuer(issuer.map(str::to_owned))
        .with_account_name(account.to_owned())
        .with_digits(DIGITS)
        .with_step_duration(STEP_SECONDS)
        .build()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use totp_rs::Builder;

    #[test]
    fn generated_secret_verifies_its_current_code() {
        let secret = new_secret();
        let totp = Builder::new()
            .with_secret(Secret::try_from_base32(&secret).unwrap())
            .with_digits(DIGITS)
            .with_step_duration(STEP_SECONDS)
            .build()
            .unwrap();

        assert!(verify(&secret, &totp.generate_current().to_string()).unwrap());
        assert!(!verify(&secret, "abcdef").unwrap());
    }

    #[test]
    fn provisioning_uri_defaults_to_totp() {
        let uri = provisioning_uri(
            "KRSXG5CTMVRXEZLUKN2XAZLSKNSWG4TFOQ",
            "Laravel Rust",
            "a@b.c",
        )
        .unwrap();

        assert!(uri.starts_with("otpauth://totp/"));
        assert!(uri.contains("issuer=Laravel%20Rust"));
    }

    #[test]
    fn qr_renders_svg() {
        let svg = qr_svg("otpauth://totp/example").unwrap();

        assert!(svg.contains("<svg"));
        assert!(svg.contains("</svg>"));
    }
}

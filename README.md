# two-factor-svg

TOTP (RFC 6238) two-factor authentication helpers with **SVG QR codes**, for Rust.

Framework-agnostic: no web framework dependency, no PHP, no `php-gd`. Drop it into Axum, Actix, Laravel for Rust, or a CLI.

## What it does

- Generates 160-bit base32 secrets for authenticator apps.
- Builds `otpauth://totp/...` provisioning URIs.
- Renders the provisioning URI as a scalable SVG QR code.
- Verifies submitted 6-digit codes (SHA-1, 30-second step, ±1 step skew).

## Install

```toml
[dependencies]
two-factor-svg = { git = "https://github.com/firdausrasidi/two-factor-svg", tag = "v0.1.0" }
```

Until the crate is published on crates.io. The crate is named `two-factor-svg`, so Rust imports it as `two_factor_svg`.

## Quick start

```rust
use two_factor_svg::{new_secret, provisioning_uri, qr_svg, verify};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let secret = new_secret();
    let uri = provisioning_uri(&secret, "My App", "user@example.com")?;

    // Save this SVG and show it to the user, or serve it from a route.
    std::fs::write("qr.svg", qr_svg(&uri)?)?;

    // Later, when the user submits a code:
    let ok = verify(&secret, "123456")?;
    println!("{ok}");

    Ok(())
}
```

Run the bundled examples:

```sh
cargo run --example render_qr   # writes qr.svg
cargo run --example verify      # round-trips a generated code
```

## API

| Function | Purpose |
| --- | --- |
| `new_secret() -> String` | New base32 secret (160 bits). Store this per user. |
| `provisioning_uri(secret, issuer, account) -> Result<String, Error>` | `otpauth://` URI for authenticator apps. |
| `qr_svg(text) -> Result<String, Error>` | Renders any text as a 240×240 SVG QR code. |
| `verify(secret, code) -> Result<bool, Error>` | Checks a 6-digit code against the current time window. |

## Serving the QR (Laravel for Rust)

Serve the SVG from its own route so the page can use a plain `<img>` tag:

```rust
use laravel::prelude::*;
use laravel::view::Html;

pub async fn qr(session: Session) -> laravel::Result<Response> {
    let secret: String = session.get("two_factor.pending").unwrap_or_else(|| {
        let secret = two_factor_svg::new_secret();
        session.put("two_factor.pending", &secret);
        secret
    });

    let uri = two_factor_svg::provisioning_uri(&secret, "My App", "user@example.com")?;

    Ok(Html::raw(two_factor_svg::qr_svg(&uri)?).with_header("content-type", "image/svg+xml"))
}
```

```tsx
<img src="/2fa/qr" alt="Two-factor QR code" />
```

Verify the submitted code with an Inertia form:

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct VerifyCode {
    #[validate(required, regex(r"\A[0-9]{6}\z"))]
    pub code: String,
}

pub async fn verify(
    session: Session,
    Valid(input): Valid<VerifyCode>,
) -> laravel::Result<Redirect> {
    if !two_factor_svg::verify(&secret(&session), &input.code)? {
        return Ok(Redirect::to("/2fa").with("status", "Invalid code."));
    }

    session.put("two_factor.enabled", true);

    Ok(Redirect::to("/2fa").with("status", "Two-factor enabled."))
}
```

## Security notes

This crate only implements the TOTP/QR primitives. The application must:

- store enrollment secrets **encrypted** at rest and never log them;
- bind the secret to the authenticated user, not to a browser session;
- validate the code format before checking it;
- rate-limit verification attempts;
- enforce single-use codes if required (this crate accepts any code inside the time window, including a code that was already used);
- serve everything over HTTPS.

The QR code contains the secret. Treat the enrollment page like a password page.

## License

MIT (see [LICENSE](LICENSE)).

QR rendering uses [`qrcode`](https://crates.io/crates/qrcode) (Apache-2.0); TOTP uses [`totp-rs`](https://crates.io/crates/totp-rs) (MIT).

//! The signature both payment services put on a webhook: HMAC-SHA256 over the
//! time it was signed at, a dot and the body, in hex.

use aws_lc_rs::hmac;

/// How old a signed event may be, in seconds: the default of both services.
const TOLERANCE_SECONDS: i64 = 300;

/// Whether one of `candidates` signs `body` at `at`, within the tolerance of
/// `now`.
pub(super) fn verify(body: &[u8], at: i64, candidates: &[&str], secret: &str, now: i64) -> bool {
    if (now - at).abs() > TOLERANCE_SECONDS {
        return false;
    }
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    candidates
        .iter()
        .filter_map(|c| hex::decode(c).ok())
        .any(|c| hmac::verify(&key, &signed_bytes(body, at), &c).is_ok())
}

/// The signature of `body` at `at`.
pub(super) fn sign(body: &[u8], at: i64, secret: &str) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    hex::encode(hmac::sign(&key, &signed_bytes(body, at)))
}

fn signed_bytes(body: &[u8], at: i64) -> Vec<u8> {
    [at.to_string().as_bytes(), b".", body].concat()
}

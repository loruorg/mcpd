//! Secrets a project saves, encrypted before they are stored.
//!
//! A project's Slack URL, signing secret or model API key has to be read back
//! by the daemon, so it cannot be a digest the way a key of mcpd's own is. It
//! is sealed with a key that comes from the daemon's configuration and never
//! reaches the database, so a copy of the database holds nothing that can be
//! used. Each value is bound to its project and its purpose: a sealed value
//! moved to another project's row does not open.

use aws_lc_rs::aead::{Aad, LessSafeKey, Nonce, UnboundKey, AES_256_GCM, NONCE_LEN};
use base64::engine::general_purpose::STANDARD_NO_PAD as B64;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The shortest key accepted, in characters.
pub const MIN_KEY_CHARS: usize = 32;

/// A secret as it is stored.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Sealed(String);

impl std::fmt::Debug for Sealed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("<sealed>")
    }
}

/// Why a secret cannot be stored or read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SealError {
    /// The daemon has no key to seal with.
    #[error(
        "this daemon cannot store secrets: start it with --secret-key (or MCPD_SECRET_KEY) set \
         to 32 or more random characters"
    )]
    NoKey,
    /// No configured key opens the value.
    #[error(
        "a stored secret cannot be opened with the daemon's --secret-key; save the secret again, \
         or start the daemon with the key it was saved under"
    )]
    WrongKey,
}

/// The daemon's sealing keys. The first one seals; every one opens, so a key
/// can be replaced by putting the new one in front.
#[derive(Default)]
pub struct Sealer(Vec<LessSafeKey>);

impl std::fmt::Debug for Sealer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Sealer({} keys)", self.0.len())
    }
}

impl Sealer {
    /// Read the configured keys.
    ///
    /// # Errors
    /// A message for the operator when a key is too short to protect anything.
    pub fn new(keys: &[String]) -> Result<Self, String> {
        let keys = keys.iter().map(|k| k.trim()).filter(|k| !k.is_empty());
        keys.map(|k| {
            if k.chars().count() < MIN_KEY_CHARS {
                return Err(format!(
                    "--secret-key is {} characters; use {MIN_KEY_CHARS} or more, such as the \
                     output of: openssl rand -hex 32",
                    k.chars().count()
                ));
            }
            // The label keeps this key apart from any other use of the same
            // text.
            let digest = Sha256::new().chain_update("mcpd sealed secret v1").chain_update(k);
            UnboundKey::new(&AES_256_GCM, &digest.finalize())
                .map(LessSafeKey::new)
                .map_err(|_| "--secret-key could not be used as a key".to_owned())
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Self)
    }

    /// Whether secrets can be stored at all.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        !self.0.is_empty()
    }

    /// Seal `secret` for one purpose of one project.
    ///
    /// # Errors
    /// [`SealError::NoKey`] when the daemon has no key.
    pub fn seal(&self, project: &str, purpose: &str, secret: &str) -> Result<Sealed, SealError> {
        let key = self.0.first().ok_or(SealError::NoKey)?;
        let nonce: [u8; NONCE_LEN] = rand::random();
        let mut body = secret.as_bytes().to_vec();
        key.seal_in_place_append_tag(
            Nonce::assume_unique_for_key(nonce),
            binding(project, purpose),
            &mut body,
        )
        .map_err(|_| SealError::NoKey)?;
        Ok(Sealed(format!("v1:{}", B64.encode([&nonce[..], &body].concat()))))
    }

    /// Open a sealed value under the project and purpose it was sealed for.
    ///
    /// # Errors
    /// [`SealError::WrongKey`] when no key opens it.
    pub fn open(&self, project: &str, purpose: &str, s: &Sealed) -> Result<String, SealError> {
        if self.0.is_empty() {
            return Err(SealError::NoKey);
        }
        let raw = s.0.strip_prefix("v1:").and_then(|b| B64.decode(b).ok());
        let raw = raw.filter(|r| r.len() > NONCE_LEN).ok_or(SealError::WrongKey)?;
        let (nonce, body) = raw.split_at(NONCE_LEN);
        self.0
            .iter()
            .find_map(|key| {
                let mut body = body.to_vec();
                let nonce = Nonce::try_assume_unique_for_key(nonce).ok()?;
                let open = key.open_in_place(nonce, binding(project, purpose), &mut body).ok()?;
                String::from_utf8(open.to_vec()).ok()
            })
            .ok_or(SealError::WrongKey)
    }
}

/// What a value is bound to. The length keeps two different pairs from
/// running together into the same bytes.
fn binding(project: &str, purpose: &str) -> Aad<Vec<u8>> {
    Aad::from(format!("{}:{project}:{purpose}", project.len()).into_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(c: char) -> String {
        c.to_string().repeat(MIN_KEY_CHARS)
    }

    #[test]
    fn a_secret_opens_only_for_its_own_project_and_purpose() {
        let s = Sealer::new(&[key('a')]).unwrap();
        let sealed = s.seal("shop", "destination", "hunter2").unwrap();
        assert!(!serde_json::to_string(&sealed).unwrap().contains("hunter2"));
        assert_eq!(s.open("shop", "destination", &sealed).unwrap(), "hunter2");
        assert_eq!(s.open("bank", "destination", &sealed), Err(SealError::WrongKey));
        assert_eq!(s.open("shop", "model", &sealed), Err(SealError::WrongKey));
        assert_ne!(sealed, s.seal("shop", "destination", "hunter2").unwrap(), "a fixed nonce");
    }

    #[test]
    fn a_replaced_key_still_opens_what_it_sealed() {
        let old = Sealer::new(&[key('a')]).unwrap().seal("p", "x", "s").unwrap();
        let both = Sealer::new(&[key('b'), key('a')]).unwrap();
        assert_eq!(both.open("p", "x", &old).unwrap(), "s");
        let new = both.seal("p", "x", "s").unwrap();
        assert_eq!(Sealer::new(&[key('b')]).unwrap().open("p", "x", &new).unwrap(), "s");
        assert_eq!(
            Sealer::new(&[key('b')]).unwrap().open("p", "x", &old),
            Err(SealError::WrongKey)
        );
    }

    #[test]
    fn no_key_and_a_short_key_are_refused() {
        assert_eq!(Sealer::new(&[]).unwrap().seal("p", "x", "s"), Err(SealError::NoKey));
        assert!(Sealer::new(&["short".into()]).unwrap_err().contains("openssl rand"));
        assert!(!Sealer::new(&[" ".into()]).unwrap().is_ready());
    }
}

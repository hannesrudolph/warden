//! Identity derivation helpers and authentication resolver interfaces.
//!
//! Account-anchor and PKCE helpers are implemented. HS256 and OIDC token
//! verification are unavailable and return explicit errors.

use std::fmt;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use sha2::{Digest, Sha256};
use warden_core::{Error, FamiliarId, Result};

/// Turn a bearer credential into a verified identity.
pub trait IdentityResolver: Send + Sync {
    /// Verify `token` and derive the stable familiar identity. Fail closed:
    /// bad signature, expired `exp`, or a reserved/empty `sub` => `Error::Denied`.
    fn resolve(&self, token: &str) -> Result<FamiliarId>;
}

/// A resolved identity. Authentication must happen before constructing this value.
#[derive(Clone, PartialEq, Eq)]
pub struct Familiar {
    pub issuer: String,
    pub subject: String, // verified IdP `sub` claim (auth.py:401) — the account anchor input
    pub character: String, // stable per-account suffix; multi-character = many under one anchor
    pub player_id: String, // = format!("{}-{}", sha256(subject)[..32], character)
    pub display_name: String, // coven FamiliarContext.display_name (harness.rs:264)
}

impl fmt::Debug for Familiar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Familiar")
            .field("issuer", &self.issuer)
            .field("subject", &"<redacted>")
            .field("character", &self.character)
            .field("player_id", &self.player_id)
            .field("display_name", &"<redacted>")
            .finish()
    }
}

impl Familiar {
    /// Derive a 128-bit account anchor from the verified subject.
    ///
    /// The original scaffold proposed eight hex characters (32 bits), which is
    /// too collision-prone for an identity namespace.
    pub fn account_anchor(issuer: &str, subject: &str) -> Result<String> {
        validate_identity_component("issuer", issuer)?;
        validate_identity_component("subject", subject)?;

        let mut hasher = Sha256::new();
        hasher.update(b"warden-identity-anchor-v1\0");
        hasher.update((issuer.len() as u64).to_be_bytes());
        hasher.update(issuer.as_bytes());
        hasher.update((subject.len() as u64).to_be_bytes());
        hasher.update(subject.as_bytes());
        let digest = hasher.finalize();
        Ok(hex_lower(&digest[..16]))
    }

    /// Compose the registry key as `<anchor>-<character>`.
    pub fn player_id(issuer: &str, subject: &str, character: &str) -> Result<String> {
        validate_character(character)?;
        Ok(format!(
            "{}-{character}",
            Self::account_anchor(issuer, subject)?
        ))
    }
}

fn validate_identity_component(name: &str, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(Error::InvalidInput(format!(
            "identity {name} must not be empty"
        )));
    }
    if value.len() > 4096 {
        return Err(Error::InvalidInput(format!(
            "identity {name} exceeds 4096 bytes"
        )));
    }
    Ok(())
}

fn validate_character(character: &str) -> Result<()> {
    if character.is_empty() || character.len() > 64 {
        return Err(Error::InvalidInput(
            "character must be between 1 and 64 bytes".to_owned(),
        ));
    }
    if character.trim() != character {
        return Err(Error::InvalidInput(
            "character must not have surrounding whitespace".to_owned(),
        ));
    }
    if !character
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
    {
        return Err(Error::InvalidInput(
            "character may contain only ASCII letters, digits, '-' and '_'".to_owned(),
        ));
    }
    if character.eq_ignore_ascii_case("local") || character.eq_ignore_ascii_case("__public__") {
        return Err(Error::Denied("reserved character name".to_owned()));
    }
    Ok(())
}

fn hex_lower(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(char::from(HEX[usize::from(byte >> 4)]));
        output.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    output
}

/// Placeholder for an HS256 session-cookie resolver.
pub struct HsJwtResolver {
    _cookie_secret: Vec<u8>,
}

impl HsJwtResolver {
    pub fn new(cookie_secret: Vec<u8>) -> Result<Self> {
        if cookie_secret.len() < 32 {
            return Err(Error::InvalidInput(
                "HS256 cookie secret must be at least 32 bytes".to_owned(),
            ));
        }
        Ok(Self {
            _cookie_secret: cookie_secret,
        })
    }
}

impl IdentityResolver for HsJwtResolver {
    fn resolve(&self, _token: &str) -> Result<FamiliarId> {
        Err(Error::NotImplemented(
            "HS256 token verification is not implemented",
        ))
    }
}

/// Placeholder for an OIDC id-token resolver.
pub struct OidcResolver {
    _jwks_uri: String,
    _issuer: String,
}

impl OidcResolver {
    pub fn new(jwks_uri: String, issuer: String) -> Result<Self> {
        if jwks_uri.trim().is_empty() || issuer.trim().is_empty() {
            return Err(Error::InvalidInput(
                "OIDC issuer and JWKS URI must not be empty".to_owned(),
            ));
        }
        Ok(Self {
            _jwks_uri: jwks_uri,
            _issuer: issuer,
        })
    }

    /// PKCE S256 challenge from a verifier (RFC 7636).
    pub fn code_challenge(verifier: &str) -> Result<String> {
        if !(43..=128).contains(&verifier.len())
            || !verifier.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
            })
        {
            return Err(Error::InvalidInput(
                "PKCE verifier must be 43-128 unreserved ASCII characters".to_owned(),
            ));
        }

        Ok(URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes())))
    }
}

impl IdentityResolver for OidcResolver {
    fn resolve(&self, _token: &str) -> Result<FamiliarId> {
        Err(Error::NotImplemented(
            "OIDC discovery and token verification are not implemented",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Familiar, HsJwtResolver, OidcResolver};

    #[test]
    fn account_anchor_is_stable_issuer_bound_and_128_bits() {
        let anchor = Familiar::account_anchor("https://issuer.example", "subject-123")
            .expect("valid subject should produce an anchor");
        assert_eq!(anchor.len(), 32);
        assert_eq!(
            anchor,
            Familiar::account_anchor("https://issuer.example", "subject-123")
                .expect("same subject should produce the same anchor")
        );
        assert_ne!(
            anchor,
            Familiar::account_anchor("https://other.example", "subject-123")
                .expect("different issuer should produce a different anchor")
        );
    }

    #[test]
    fn player_id_rejects_empty_or_unsafe_characters() {
        assert!(Familiar::player_id("issuer", "subject", "").is_err());
        assert!(Familiar::player_id("issuer", "subject", "../admin").is_err());
        assert!(Familiar::player_id("issuer", "subject", "__PUBLIC__").is_err());
        assert!(Familiar::player_id("issuer", "subject", "builder_1").is_ok());
    }

    #[test]
    fn pkce_matches_rfc_7636_vector() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge =
            OidcResolver::code_challenge(verifier).expect("RFC verifier should be accepted");
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }

    #[test]
    fn pkce_rejects_short_or_non_ascii_verifiers() {
        assert!(OidcResolver::code_challenge("short").is_err());
        assert!(
            OidcResolver::code_challenge("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaé").is_err()
        );
    }

    #[test]
    fn hs256_requires_a_full_strength_secret() {
        assert!(HsJwtResolver::new(vec![0_u8; 31]).is_err());
        assert!(HsJwtResolver::new(vec![0_u8; 32]).is_ok());
    }

    #[test]
    fn familiar_debug_output_redacts_identity_claims() {
        let familiar = Familiar {
            issuer: "https://issuer.example".to_owned(),
            subject: "private-subject".to_owned(),
            character: "builder".to_owned(),
            player_id: "anchor-builder".to_owned(),
            display_name: "Private Name".to_owned(),
        };

        let rendered = format!("{familiar:?}");
        assert!(rendered.contains("anchor-builder"));
        assert!(!rendered.contains("private-subject"));
        assert!(!rendered.contains("Private Name"));
    }
}

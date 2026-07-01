//! warden-identity — portable, first-class agent identity (the "familiar").
//! Resolve an auth token/subject to a STABLE `FamiliarId`; multi-character per account.
//!
//! PORT FROM:
//!   - omnigent  server/passwords.py:39,51        argon2id hash + constant-time,
//!                                                 enumeration-safe verify (the `accounts` provider)
//!   - omnigent  server/oidc.py:26-45             PKCE S256 (RFC 7636): verifier -> challenge
//!   - omnigent  server/oidc.py:50-73             mint_session_cookie — HS256 JWT, `sub`/`exp`/`provider`
//!   - omnigent  server/auth.py:391-402           the READ side: jwt.decode(HS256) -> `sub` claim;
//!                                                 reserved-user reject = the trust boundary
//!   - coven     coven-cli/src/familiar_identity.rs:23-35   resolve(id) -> FamiliarContext{id,display_name,role}
//!   - coven     coven-cli/src/harness.rs:261-267           the FamiliarContext contract itself
//!   - world-identity-plan.md:24-33               account-anchor + character model:
//!                                                 player_id = sha256(subject)[:8 hex] "-" <stable-char>
//!
//! Corpus note (../../analysis/omnigent.md:34,114): auth-disabled `user_id is None` short-circuits
//! every ownership check — total exposure. So resolution FAILS CLOSED: no verified subject =>
//! no FamiliarId => the chokepoint has nothing to key on and denies. The account-anchor is
//! SERVER-DERIVED (sha256 of the IdP subject), never client-chosen — that is what makes coven's
//! reputation/economy unforgeable (world-identity-plan.md:30-32).
#![allow(dead_code, unused)]

use warden_core::{Error, FamiliarId, Result};

/// The one contract the chokepoint calls to turn a bearer credential into identity.
/// A token source is HS256 session-cookie (accounts), OIDC id_token (JWKS RS256/ES256),
/// or a trusted-proxy header — all collapse to a verified subject, then to a `FamiliarId`.
pub trait IdentityResolver: Send + Sync {
    /// Verify `token` and derive the stable familiar identity. Fail closed:
    /// bad signature, expired `exp`, or a reserved/empty `sub` => `Error::Denied`.
    fn resolve(&self, token: &str) -> Result<FamiliarId>;
}

/// A resolved agent identity. `player_id` = the wire/registry key the whole
/// substrate stakes reputation against; it is `<anchor>-<character>`, anchor
/// server-derived so it cannot be forged (world-identity-plan.md:24-32).
pub struct Familiar {
    pub subject: String,   // verified IdP `sub` claim (auth.py:401) — the account anchor input
    pub character: String, // stable per-account suffix; multi-character = many under one anchor
    pub player_id: String, // = format!("{}-{}", sha256(subject)[..8], character)
    pub display_name: String, // coven FamiliarContext.display_name (harness.rs:264)
}

impl Familiar {
    /// Derive the unforgeable account anchor: `sha256(subject)[..8 hex]`.
    /// PORT: world-identity-plan.md:24-26 — FIXED-WIDTH, server-side only.
    pub fn account_anchor(subject: &str) -> String {
        todo!("sha256(subject) -> first 8 hex chars; std-only needs a vendored sha256")
    }

    /// Compose the registry key. `<anchor>-<character>`; least-privilege token
    /// scope is `put=["players/<anchor>-<char>"]` (world-identity-plan.md:33).
    pub fn player_id(subject: &str, character: &str) -> String {
        todo!("format!(\"{{}}-{{}}\", Self::account_anchor(subject), character)")
    }
}

/// HS256 session-cookie / accounts resolver — the omnigent default provider.
/// PORT: oidc.py:50-73 (mint) is the inverse of auth.py:391-402 (this read path).
pub struct HsJwtResolver {
    cookie_secret: Vec<u8>, // symmetric key; a leak forges any session (omnigent.md:114)
    // reserved-user denylist ("local","__public__") · exp skew · character selector ...
}

impl IdentityResolver for HsJwtResolver {
    fn resolve(&self, _token: &str) -> Result<FamiliarId> {
        todo!("decode HS256 with cookie_secret; reject on InvalidToken/exp/reserved-sub; \
               subject -> Familiar::player_id -> FamiliarId (auth.py:391-402)")
    }
}

/// OIDC id_token resolver — real `.well-known` discovery + JWKS RS256/ES256 + PKCE S256.
/// PORT: oidc.py:26-45 (PKCE) + JWKS verification path; the strong, IdP-anchored tier.
pub struct OidcResolver {
    jwks_uri: String,
    issuer: String,
    // audience · email_verified gate · key cache · PKCE verifier store ...
}

impl OidcResolver {
    /// PKCE S256 challenge from a verifier (RFC 7636). PORT: oidc.py:35-45.
    pub fn code_challenge(_verifier: &str) -> String {
        todo!("base64url(sha256(verifier)) with padding stripped — oidc.py:43-44")
    }
}

impl IdentityResolver for OidcResolver {
    fn resolve(&self, _token: &str) -> Result<FamiliarId> {
        todo!("fetch JWKS, verify id_token RS256/ES256 against issuer+aud, require \
               email_verified, take `sub` -> Familiar::player_id (omnigent.md:26)")
    }
}

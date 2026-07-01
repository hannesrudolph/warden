//! LLM gateway interfaces and credential metadata helpers.
//!
//! Provider routing, credential injection, and MCP execution are not yet
//! implemented and fail explicitly.

use std::fmt;

use warden_core::{Error, FamiliarId, Result, SessionId};

pub trait Gateway: Send + Sync {
    fn forward(&self, request: LlmRequest) -> Result<LlmResponse>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CredentialKind {
    Centralized,
    Byok,
}

/// Non-secret credential metadata. The source secret is never retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CredentialInfo {
    pub kind: CredentialKind,
    pub hint: String,
    pub length: usize,
}

impl CredentialInfo {
    pub fn from_secret(kind: CredentialKind, secret: &str) -> Self {
        let length = secret.len();
        let hint = if secret.is_ascii() && length >= 8 {
            format!("****{}", &secret[length - 4..])
        } else {
            "****".to_owned()
        };
        Self { kind, hint, length }
    }
}

#[derive(Clone)]
pub struct LlmRequest {
    pub session: SessionId,
    pub familiar: FamiliarId,
    pub model: String,
    pub body_json: String,
}

impl fmt::Debug for LlmRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LlmRequest")
            .field("session", &self.session)
            .field("familiar", &self.familiar)
            .field("model", &self.model)
            .field("body_json", &"<redacted>")
            .finish()
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct LlmResponse {
    pub body_json: String,
    pub usage: Usage,
}

impl fmt::Debug for LlmResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LlmResponse")
            .field("body_json", &"<redacted>")
            .field("usage", &self.usage)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usage {
    pub input_tokens: u64,
    pub output_tokens: u64,
}

#[derive(Debug, Default)]
pub struct ControlPlaneGateway;

impl Gateway for ControlPlaneGateway {
    fn forward(&self, _request: LlmRequest) -> Result<LlmResponse> {
        Err(Error::NotImplemented(
            "provider routing, credential injection, and MCP inner loop",
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProviderRoute {
    pub account: String,
    pub model: String,
    pub cooldown_until_ms: u64,
}

pub trait ToolInjector: Send + Sync {
    fn allowed_tools(&self, request: &LlmRequest) -> Result<Vec<String>>;
    fn call(&self, tool_id: &str, args_json: &str) -> Result<String>;
}

#[cfg(test)]
mod tests {
    use super::{CredentialInfo, CredentialKind, LlmRequest, LlmResponse, Usage};
    use warden_core::{FamiliarId, SessionId};

    #[test]
    fn credential_metadata_never_retains_the_full_secret() {
        let credential = "example-credential-12345678";
        let info = CredentialInfo::from_secret(CredentialKind::Byok, credential);

        assert_eq!(info.length, credential.len());
        assert_eq!(info.hint, "****5678");
        assert!(!format!("{info:?}").contains(credential));
    }

    #[test]
    fn short_or_non_ascii_secrets_are_fully_masked() {
        assert_eq!(
            CredentialInfo::from_secret(CredentialKind::Centralized, "short").hint,
            "****"
        );
        assert_eq!(
            CredentialInfo::from_secret(CredentialKind::Centralized, "sécret-token").hint,
            "****"
        );
    }

    #[test]
    fn request_debug_output_redacts_prompt_body() {
        let request = LlmRequest {
            session: SessionId("session-1".to_owned()),
            familiar: FamiliarId("familiar-1".to_owned()),
            model: "model".to_owned(),
            body_json: r#"{"prompt":"secret customer data"}"#.to_owned(),
        };

        let rendered = format!("{request:?}");
        assert!(rendered.contains("<redacted>"));
        assert!(!rendered.contains("secret customer data"));
    }

    #[test]
    fn response_debug_output_redacts_model_output() {
        let response = LlmResponse {
            body_json: r#"{"output":"private generated data"}"#.to_owned(),
            usage: Usage {
                input_tokens: 1,
                output_tokens: 2,
            },
        };

        let rendered = format!("{response:?}");
        assert!(rendered.contains("<redacted>"));
        assert!(!rendered.contains("private generated data"));
    }
}

//! warden-gateway — LLM gateway + router.  Central key in the CONTROL PLANE, never the harness.
//!
//! PORT FROM: coder/aibridge  (the governance-first router; the clean counter to 9router)
//!   - intercept/credential.go:25-31          central↔BYOK switch recorded as {kind, masked-hint, length}; secret NEVER retained
//!   - intercept/client_headers.go:34-73       strip client Authorization/X-Api-Key; SDK re-injects provider creds → NO impersonation
//!   - mcp/tool.go:108-117,124-160             `bmcp_` server-side tool namespacing + regex allow/deny FilterAllowedTools
//!   - intercept/messages/blocking.go:107-148  server-side inner loop: reinvoke until a tool_result, accumulate masked per-user usage
//! ALSO: 9router pivot-through-OpenAI IR + per-(account,model) cooldown-lock fallback
//!   - ../../repos/9router  open-sse/translator/index.js  ·  open-sse/services/accountFallback.js
//! CORPUS VERDICT (../../analysis/coder-org-collection.md §3b, ../../analysis/9router.md): hold the key in the
//!   control plane, mask usage per user, inject org MCP server-side — and DO NOT forge headers (9router's cloaking = the sin).
#![allow(dead_code, unused)]

use warden_core::{FamiliarId, Result, SessionId, Verdict};

/// The one contract a harness calls instead of talking to a provider directly.
/// The central key lives behind this trait (control plane); the caller never sees it.
pub trait Gateway: Send + Sync {
    fn forward(&self, req: LlmRequest) -> Result<LlmResponse>;
}

/// How a request authenticated. The secret itself is masked on ingest and dropped.
/// PORT: aibridge credential.go:11-13 (CredentialKindCentralized / CredentialKindBYOK).
pub enum CredentialKind { Centralized, Byok }

/// Masked credential metadata — recorded for attribution, secret never retained.
/// PORT: aibridge credential.go:25-31 NewCredentialInfo (Hint = MaskSecret, Length = len).
pub struct CredentialInfo { pub kind: CredentialKind, pub hint: String, pub length: usize }

pub struct LlmRequest {
    pub session: SessionId,
    pub familiar: FamiliarId,
    pub model: String,
    pub body_json: String,   // OpenAI-shaped canonical IR (9router pivot); translated per-provider on dispatch
}

pub struct LlmResponse { pub body_json: String, pub usage: Usage }

/// Per-user masked usage — the attribution the harness is NOT trusted to report.
pub struct Usage { pub input_tokens: u64, pub output_tokens: u64 }

/// Central-key router: masks creds, injects org MCP tools server-side, routes with fallback.
pub struct ControlPlaneGateway {
    routes: Vec<ProviderRoute>,
    // central key handle · masked-usage sink · MCP tool registry ... (expand)
}

impl Gateway for ControlPlaneGateway {
    fn forward(&self, _req: LlmRequest) -> Result<LlmResponse> {
        // PORT aibridge blocking.go:107-148 — server-side inner loop: dispatch, if the model
        // asks a bmcp_ tool run it HERE and feed the tool_result back, loop until done;
        // record masked per-user token usage each turn. Strip client auth, SDK sets provider key.
        todo!("mask cred · inject+run org MCP tools server-side · route with cooldown fallback · record usage")
    }
}

/// One upstream account for a model. Fallback walks these; a rate-limited one is cooled per model.
/// PORT: 9router accountFallback.js — per-(account,model) cooldown, honor provider resetsAtMs over backoff.
pub struct ProviderRoute { pub account: String, pub model: String, pub cooldown_until_ms: u64 }

/// Org-administered MCP tool injected + executed in the control plane (never the harness).
/// PORT: aibridge mcp/tool.go — EncodeToolID(`bmcp_<server>_<tool>`) + FilterAllowedTools(allow, deny).
pub trait ToolInjector: Send + Sync {
    /// Namespace + filter the org tool set for this request (denylist supersedes allowlist).
    fn allowed_tools(&self, req: &LlmRequest) -> Result<Vec<String>>;
    /// Run one injected tool server-side; result is fed back into the inner loop.
    fn call(&self, tool_id: &str, args_json: &str) -> Result<String>;
}

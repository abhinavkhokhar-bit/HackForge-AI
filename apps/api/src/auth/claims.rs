//! Supabase JWT claims definition and parsing.

use serde::{Deserialize, Serialize};

/// Standard claims payload in a Supabase Auth access token.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupabaseClaims {
    /// Subject identifier (user UUID).
    pub sub: String,

    /// Intended audience (typically "authenticated").
    pub aud: String,

    /// Expiration timestamp in seconds since Unix epoch.
    pub exp: u64,

    /// Not-before timestamp in seconds since Unix epoch.
    pub nbf: Option<u64>,

    /// Issuer URL (e.g. "https://<project-ref>.supabase.co/auth/v1").
    pub iss: String,

    /// User email address, if confirmed and present.
    pub email: Option<String>,

    /// Supabase role (e.g. "authenticated").
    pub role: Option<String>,

    /// Optional session identifier.
    pub session_id: Option<String>,

    /// Application-level metadata (roles, providers).
    #[serde(default)]
    pub app_metadata: serde_json::Value,

    /// User-level metadata.
    #[serde(default)]
    pub user_metadata: serde_json::Value,
}

//! Authentication and identity domain models.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Verified identity extracted from a validated Supabase Auth JWT.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthenticatedUser {
    /// Unique user UUID from JWT `sub` claim.
    pub id: Uuid,
    /// Verified email from JWT `email` claim, if present.
    pub email: Option<String>,
    /// Supabase user role from JWT `role` claim (defaults to "authenticated").
    pub role: String,
    /// Whether user holds verified server-side administrative authority.
    #[serde(default)]
    pub is_admin: bool,
}

impl AuthenticatedUser {
    pub fn new(id: Uuid, email: Option<String>, role: String) -> Self {
        let is_admin = role == "admin" || role == "service_role";
        Self {
            id,
            email,
            role,
            is_admin,
        }
    }

    pub fn with_admin(mut self, is_admin: bool) -> Self {
        self.is_admin = is_admin;
        self
    }
}

/// Permitted cryptographic algorithms for JWT signing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum JwtAlgorithm {
    Hs256,
    Rs256,
    Es256,
}

impl JwtAlgorithm {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Hs256 => "HS256",
            Self::Rs256 => "RS256",
            Self::Es256 => "ES256",
        }
    }
}

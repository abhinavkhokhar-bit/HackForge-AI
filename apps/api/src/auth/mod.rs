//! Authentication and authorization module for HackForge AI.

pub mod claims;
pub mod jwks;
pub mod middleware;
pub mod service;

pub use claims::SupabaseClaims;
pub use jwks::{JwksClient, JwksError};
pub use middleware::{require_auth, AdminIdentity, AdminUser, AuthUser};
pub use service::{AuthError, AuthService, VerificationStrategy};

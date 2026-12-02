//! Core JWT verification service for Supabase Authentication.

use super::claims::SupabaseClaims;
use super::jwks::{JwksClient, JwksError};
use crate::config::AppConfig;
use domain::AuthenticatedUser;
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use std::sync::Arc;
use uuid::Uuid;

/// Typed authentication errors mapped to safe HTTP responses.
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Missing Authorization header or Bearer scheme")]
    MissingCredentials,

    #[error("Malformed Authorization token format")]
    MalformedToken,

    #[error("Token header algorithm is not permitted: {0:?}")]
    UnsupportedAlgorithm(Algorithm),

    #[error("Missing 'kid' in token header for asymmetric verification")]
    MissingKeyId,

    #[error("Signature verification failed or token expired: {0}")]
    VerificationFailed(String),

    #[error("Token 'sub' claim is not a valid UUID")]
    InvalidSubject,

    #[error("Invalid token claims: {0}")]
    InvalidClaims(String),

    #[error("JWKS client failure: {0}")]
    JwksError(#[from] JwksError),
}

/// Verification strategy based on configured secrets or JWKS.
pub enum VerificationStrategy {
    /// Asymmetric verification via Supabase JWKS endpoint (RS256 / ES256).
    Asymmetric(JwksClient),
    /// Symmetric verification using pre-shared secret (HS256).
    Symmetric(DecodingKey),
}

/// Thread-safe service for validating Supabase JWT access tokens.
#[derive(Clone)]
pub struct AuthService {
    expected_issuer: String,
    expected_audience: String,
    strategy: Arc<VerificationStrategy>,
}

impl AuthService {
    /// Creates an AuthService from application configuration.
    ///
    /// Respects the explicit `config.auth_mode`:
    /// - `AuthMode::Symmetric`: Strictly uses pre-shared secret (HS256).
    /// - `AuthMode::Jwks`: Strictly uses asymmetric discovery via JWKS endpoint (RS256 / ES256).
    /// There is ZERO silent fallback from JWKS to symmetric secret.
    pub fn from_config(config: &AppConfig) -> Result<Self, JwksError> {
        let strategy = match config.auth_mode {
            crate::config::AuthMode::Symmetric => {
                let secret = config.supabase_jwt_secret.as_ref().ok_or_else(|| {
                    JwksError::InvalidKey("SUPABASE_JWT_SECRET required in symmetric mode".into())
                })?;
                tracing::info!("Configuring AuthService with explicit symmetric HS256 mode");
                VerificationStrategy::Symmetric(DecodingKey::from_secret(secret.as_bytes()))
            }
            crate::config::AuthMode::Jwks => {
                tracing::info!(
                    url = %config.supabase_url,
                    "Configuring AuthService with explicit asymmetric JWKS discovery"
                );
                let allow_http = config.env == domain::Environment::Development;
                let client = JwksClient::new(
                    &config.supabase_url,
                    config.supabase_jwks_cache_ttl_seconds,
                    allow_http,
                )?;
                VerificationStrategy::Asymmetric(client)
            }
        };

        Ok(Self {
            expected_issuer: config.supabase_jwt_issuer.clone(),
            expected_audience: config.supabase_jwt_audience.clone(),
            strategy: Arc::new(strategy),
        })
    }

    /// Creates an AuthService with a symmetric key (primarily for unit and integration testing).
    pub fn new_symmetric(secret: &str, issuer: &str, audience: &str) -> Self {
        Self {
            expected_issuer: issuer.to_string(),
            expected_audience: audience.to_string(),
            strategy: Arc::new(VerificationStrategy::Symmetric(DecodingKey::from_secret(
                secret.as_bytes(),
            ))),
        }
    }

    /// Verifies a raw JWT string and returns the authenticated user identity.
    ///
    /// Checks:
    /// - Non-empty bearer string.
    /// - Algorithm selection enforcement (prevents algorithm confusion attacks).
    /// - Cryptographic signature.
    /// - Issuer (`iss`) matching configured Supabase project.
    /// - Audience (`aud`) matching configured audience ("authenticated").
    /// - Expiration (`exp`) and not-before (`nbf`).
    /// - Subject (`sub`) being a valid RFC 4122 UUID.
    pub async fn verify_token(&self, raw_token: &str) -> Result<AuthenticatedUser, AuthError> {
        let token = raw_token.trim();
        if token.is_empty() {
            return Err(AuthError::MalformedToken);
        }

        // 1. Decode header without evaluating signature to inspect algorithm and kid
        let header = decode_header(token).map_err(|e| {
            tracing::debug!(error = %e, "Failed to decode JWT header");
            AuthError::MalformedToken
        })?;

        // 2. Enforce strict server-side algorithm policy
        let (decoding_key, allowed_alg) = match &*self.strategy {
            VerificationStrategy::Symmetric(key) => {
                if header.alg != Algorithm::HS256 {
                    tracing::warn!(
                        attempted_alg = ?header.alg,
                        "Rejected token: Server configured for HS256 but token used different algorithm"
                    );
                    return Err(AuthError::UnsupportedAlgorithm(header.alg));
                }
                (key.clone(), Algorithm::HS256)
            }
            VerificationStrategy::Asymmetric(jwks_client) => {
                match header.alg {
                    Algorithm::RS256 | Algorithm::ES256 => {}
                    other => {
                        tracing::warn!(
                            attempted_alg = ?other,
                            "Rejected token: Server configured for asymmetric JWKS but token used unsupported algorithm"
                        );
                        return Err(AuthError::UnsupportedAlgorithm(other));
                    }
                }

                let kid = header.kid.as_deref().ok_or(AuthError::MissingKeyId)?;
                let verified_jwk = jwks_client.get_key(kid).await?;

                // Cryptographic binding: key's validated algorithm must match the token algorithm.
                // The incoming header cannot choose an incompatible algorithm.
                if header.alg != verified_jwk.alg {
                    tracing::warn!(
                        header_alg = ?header.alg,
                        key_alg = ?verified_jwk.alg,
                        "Rejected token: header algorithm does not match key algorithm"
                    );
                    return Err(AuthError::UnsupportedAlgorithm(header.alg));
                }

                (verified_jwk.key, verified_jwk.alg)
            }
        };

        // 3. Configure strict validation parameters
        let mut validation = Validation::new(allowed_alg);
        validation.set_issuer(&[&self.expected_issuer]);
        validation.set_audience(&[&self.expected_audience]);
        validation.validate_exp = true;
        validation.validate_nbf = true;
        validation.leeway = 60; // 60 seconds clock skew tolerance

        // 4. Verify signature and claims
        let token_data = decode::<SupabaseClaims>(token, &decoding_key, &validation).map_err(|e| {
            tracing::debug!(error = %e, "JWT cryptographic signature or claims validation failed");
            AuthError::VerificationFailed(e.to_string())
        })?;

        let claims = token_data.claims;

        // 5. Validate that subject is a valid UUID
        let user_id = Uuid::parse_str(&claims.sub).map_err(|_| {
            tracing::warn!("JWT 'sub' claim is not a valid UUID");
            AuthError::InvalidSubject
        })?;

        let role = claims.role.unwrap_or_else(|| "authenticated".to_string());

        // Strict application admin derivation:
        // ONLY server-controlled signed app_metadata may grant administrative privileges.
        // - user_metadata is user-editable and strictly ignored for authorization.
        // - database role (claims.role) or 'service_role' machine tokens do NOT confer human admin authority.
        let is_admin = claims
            .app_metadata
            .get("role")
            .and_then(|r| r.as_str())
            .map_or(false, |r| r == "admin" || r == "curator")
            || claims
                .app_metadata
                .get("roles")
                .and_then(|r| r.as_array())
                .map_or(false, |arr| {
                    arr.iter().any(|v| v.as_str() == Some("admin") || v.as_str() == Some("curator"))
                });

        Ok(AuthenticatedUser::new(user_id, claims.email, role).with_admin(is_admin))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use jsonwebtoken::{encode, EncodingKey, Header};
    use serde_json::json;

    const TEST_SECRET: &str = "test_super_secret_signing_key_for_unit_tests_32_bytes!!";
    const TEST_ISSUER: &str = "https://test.supabase.co/auth/v1";
    const TEST_AUDIENCE: &str = "authenticated";

    fn create_test_token(
        sub: &str,
        iss: &str,
        aud: &str,
        exp_offset_secs: i64,
        alg: Algorithm,
        secret: &str,
    ) -> String {
        let now = chrono::Utc::now().timestamp();
        let claims = json!({
            "sub": sub,
            "iss": iss,
            "aud": aud,
            "exp": now + exp_offset_secs,
            "nbf": now - 10,
            "email": "testuser@hackforge.dev",
            "role": "authenticated"
        });

        let mut header = Header::new(alg);
        header.kid = Some("test-kid".to_string());

        encode(
            &header,
            &claims,
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .unwrap()
    }

    #[tokio::test]
    async fn test_valid_token_accepted() {
        let service = AuthService::new_symmetric(TEST_SECRET, TEST_ISSUER, TEST_AUDIENCE);
        let valid_uuid = Uuid::new_v4().to_string();
        let token = create_test_token(
            &valid_uuid,
            TEST_ISSUER,
            TEST_AUDIENCE,
            3600,
            Algorithm::HS256,
            TEST_SECRET,
        );

        let user = service.verify_token(&token).await.unwrap();
        assert_eq!(user.id.to_string(), valid_uuid);
        assert_eq!(user.email.as_deref(), Some("testuser@hackforge.dev"));
        assert_eq!(user.role, "authenticated");
    }

    #[tokio::test]
    async fn test_invalid_signature_rejected() {
        let service = AuthService::new_symmetric(TEST_SECRET, TEST_ISSUER, TEST_AUDIENCE);
        let valid_uuid = Uuid::new_v4().to_string();
        let token = create_test_token(
            &valid_uuid,
            TEST_ISSUER,
            TEST_AUDIENCE,
            3600,
            Algorithm::HS256,
            "WRONG_SECRET_KEY_12345678901234567890",
        );

        let err = service.verify_token(&token).await.unwrap_err();
        match err {
            AuthError::VerificationFailed(_) => {}
            other => panic!("Expected VerificationFailed, got: {:?}", other),
        }
    }

    #[tokio::test]
    async fn test_expired_token_rejected() {
        let service = AuthService::new_symmetric(TEST_SECRET, TEST_ISSUER, TEST_AUDIENCE);
        let valid_uuid = Uuid::new_v4().to_string();
        // Expired 100 seconds ago (exceeds 60s leeway)
        let token = create_test_token(
            &valid_uuid,
            TEST_ISSUER,
            TEST_AUDIENCE,
            -100,
            Algorithm::HS256,
            TEST_SECRET,
        );

        let err = service.verify_token(&token).await.unwrap_err();
        match err {
            AuthError::VerificationFailed(_) => {}
            other => panic!("Expected VerificationFailed, got: {:?}", other),
        }
    }

    #[tokio::test]
    async fn test_incorrect_issuer_rejected() {
        let service = AuthService::new_symmetric(TEST_SECRET, TEST_ISSUER, TEST_AUDIENCE);
        let valid_uuid = Uuid::new_v4().to_string();
        let token = create_test_token(
            &valid_uuid,
            "https://impostor.supabase.co/auth/v1",
            TEST_AUDIENCE,
            3600,
            Algorithm::HS256,
            TEST_SECRET,
        );

        let err = service.verify_token(&token).await.unwrap_err();
        match err {
            AuthError::VerificationFailed(_) => {}
            other => panic!("Expected VerificationFailed, got: {:?}", other),
        }
    }

    #[tokio::test]
    async fn test_incorrect_audience_rejected() {
        let service = AuthService::new_symmetric(TEST_SECRET, TEST_ISSUER, TEST_AUDIENCE);
        let valid_uuid = Uuid::new_v4().to_string();
        let token = create_test_token(
            &valid_uuid,
            TEST_ISSUER,
            "wrong_audience",
            3600,
            Algorithm::HS256,
            TEST_SECRET,
        );

        let err = service.verify_token(&token).await.unwrap_err();
        match err {
            AuthError::VerificationFailed(_) => {}
            other => panic!("Expected VerificationFailed, got: {:?}", other),
        }
    }

    #[tokio::test]
    async fn test_invalid_uuid_subject_rejected() {
        let service = AuthService::new_symmetric(TEST_SECRET, TEST_ISSUER, TEST_AUDIENCE);
        let token = create_test_token(
            "not-a-valid-uuid",
            TEST_ISSUER,
            TEST_AUDIENCE,
            3600,
            Algorithm::HS256,
            TEST_SECRET,
        );

        let err = service.verify_token(&token).await.unwrap_err();
        match err {
            AuthError::InvalidSubject => {}
            other => panic!("Expected InvalidSubject, got: {:?}", other),
        }
    }

    #[tokio::test]
    async fn test_unsupported_algorithm_rejected() {
        let service = AuthService::new_symmetric(TEST_SECRET, TEST_ISSUER, TEST_AUDIENCE);
        let valid_uuid = Uuid::new_v4().to_string();
        // Server configured for HS256, but token header specifies RS256
        let hs_token = create_test_token(
            &valid_uuid,
            TEST_ISSUER,
            TEST_AUDIENCE,
            3600,
            Algorithm::HS256,
            TEST_SECRET,
        );
        let mut parts: Vec<&str> = hs_token.split('.').collect();
        // Base64url({"alg":"RS256","typ":"JWT"})
        parts[0] = "eyJhbGciOiJSUzI1NiIsInR5cCI6IkpXVCJ9";
        let token = parts.join(".");

        let err = service.verify_token(&token).await.unwrap_err();
        match err {
            AuthError::UnsupportedAlgorithm(Algorithm::RS256) => {}
            other => panic!("Expected UnsupportedAlgorithm, got: {:?}", other),
        }
    }

    #[tokio::test]
    async fn test_malformed_token_rejected() {
        let service = AuthService::new_symmetric(TEST_SECRET, TEST_ISSUER, TEST_AUDIENCE);
        assert!(matches!(
            service.verify_token("").await.unwrap_err(),
            AuthError::MalformedToken
        ));
        assert!(matches!(
            service.verify_token("not.a.token").await.unwrap_err(),
            AuthError::MalformedToken
        ));
    }

    fn create_test_token_with_metadata(
        sub: &str,
        role: &str,
        app_metadata: serde_json::Value,
        user_metadata: serde_json::Value,
    ) -> String {
        let now = chrono::Utc::now().timestamp();
        let claims = json!({
            "sub": sub,
            "iss": TEST_ISSUER,
            "aud": TEST_AUDIENCE,
            "exp": now + 3600,
            "nbf": now - 10,
            "email": "test@hackforge.dev",
            "role": role,
            "app_metadata": app_metadata,
            "user_metadata": user_metadata
        });

        let mut header = Header::new(Algorithm::HS256);
        header.kid = Some("test-kid".to_string());

        encode(
            &header,
            &claims,
            &EncodingKey::from_secret(TEST_SECRET.as_bytes()),
        )
        .unwrap()
    }

    #[tokio::test]
    async fn test_admin_authorization_claims_strictness() {
        let service = AuthService::new_symmetric(TEST_SECRET, TEST_ISSUER, TEST_AUDIENCE);
        let uid = Uuid::new_v4().to_string();

        // 1. Valid admin via app_metadata.role == "admin"
        let t1 = create_test_token_with_metadata(&uid, "authenticated", json!({"role": "admin"}), json!({}));
        let u1 = service.verify_token(&t1).await.unwrap();
        assert!(u1.is_admin);

        // 2. Valid curator via app_metadata.role == "curator"
        let t2 = create_test_token_with_metadata(&uid, "authenticated", json!({"role": "curator"}), json!({}));
        let u2 = service.verify_token(&t2).await.unwrap();
        assert!(u2.is_admin);

        // 3. Valid admin via app_metadata.roles array containing "admin"
        let t3 = create_test_token_with_metadata(&uid, "authenticated", json!({"roles": ["developer", "admin"]}), json!({}));
        let u3 = service.verify_token(&t3).await.unwrap();
        assert!(u3.is_admin);

        // 4. User-editable user_metadata with "role": "admin" MUST NOT grant admin
        let t4 = create_test_token_with_metadata(&uid, "authenticated", json!({}), json!({"role": "admin"}));
        let u4 = service.verify_token(&t4).await.unwrap();
        assert!(!u4.is_admin, "user_metadata MUST NEVER grant admin access");

        // 5. Database role == "service_role" MUST NOT grant application admin access
        let t5 = create_test_token_with_metadata(&uid, "service_role", json!({}), json!({}));
        let u5 = service.verify_token(&t5).await.unwrap();
        assert!(!u5.is_admin, "service_role database role MUST NOT grant application admin");

        // 6. Database role == "admin" MUST NOT grant application admin access
        let t6 = create_test_token_with_metadata(&uid, "admin", json!({}), json!({}));
        let u6 = service.verify_token(&t6).await.unwrap();
        assert!(!u6.is_admin, "generic database role MUST NOT grant application admin");

        // 7. Ordinary user without admin claims
        let t7 = create_test_token_with_metadata(&uid, "authenticated", json!({}), json!({}));
        let u7 = service.verify_token(&t7).await.unwrap();
        assert!(!u7.is_admin);
    }
}

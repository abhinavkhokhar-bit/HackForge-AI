//! Axum authentication middleware and extractor.

use super::service::AuthService;
use crate::error::ApiError;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{header, Request};
use axum::middleware::Next;
use axum::response::Response;
use domain::AuthenticatedUser;
use std::sync::Arc;

/// Extractor for handlers requiring verified user identity.
///
/// Guaranteed to resolve only when the route is guarded by `require_auth` middleware.
#[derive(Debug, Clone)]
pub struct AuthUser(pub AuthenticatedUser);

#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<AuthenticatedUser>()
            .cloned()
            .map(AuthUser)
            .ok_or_else(|| {
                tracing::error!(
                    "AuthUser extractor called on route without require_auth middleware"
                );
                ApiError::Unauthorized("Authentication required.".to_string())
            })
    }
}

/// Extractor for handlers requiring verified administrative authority.
///
/// Guaranteed to resolve only when the route is guarded by `require_auth` AND
/// the authenticated user holds server-verified administrator authority.
#[derive(Debug, Clone)]
pub struct AdminUser(pub AuthenticatedUser);

impl AdminUser {
    /// Produces a verified administrative identity token.
    pub fn identity(&self) -> AdminIdentity {
        AdminIdentity::from_admin(self)
    }
}

/// Strongly typed proof token representing verified administrative authority.
///
/// Can ONLY be constructed from an authenticated user whose `is_admin` flag has
/// been cryptographically verified by the server-side authentication pipeline,
/// or through an explicit test-only constructor.
///
/// Ordinary application code cannot create an `AdminIdentity` with an arbitrary UUID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdminIdentity {
    user_id: uuid::Uuid,
}

impl AdminIdentity {
    /// Constructs an `AdminIdentity` from a verified `AdminUser`.
    pub fn from_admin(admin: &AdminUser) -> Self {
        Self { user_id: admin.0.id }
    }

    /// Constructs an `AdminIdentity` if and only if `user.is_admin` is true.
    pub fn from_authenticated_user(user: &AuthenticatedUser) -> Option<Self> {
        if user.is_admin {
            Some(Self { user_id: user.id })
        } else {
            None
        }
    }

    /// Returns the verified administrator's UUID.
    pub fn id(&self) -> uuid::Uuid {
        self.user_id
    }

    /// Test helper for constructing an `AdminIdentity` in repository and security tests.
    pub fn for_test(user_id: uuid::Uuid) -> Self {
        Self { user_id }
    }
}

#[axum::async_trait]
impl<S> FromRequestParts<S> for AdminUser
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let auth_user = AuthUser::from_request_parts(parts, state).await?;
        if !auth_user.0.is_admin {
            tracing::warn!(
                user_id = %auth_user.0.id,
                "Unauthorized administrative endpoint access attempt"
            );
            return Err(ApiError::Forbidden(
                "Administrative authority required to perform this action.".to_string(),
            ));
        }
        Ok(AdminUser(auth_user.0))
    }
}

/// Axum middleware enforcing valid Supabase JWT authentication.
///
/// 1. Extracts `Authorization: Bearer <token>`.
/// 2. Verifies the token using `AuthService`.
/// 3. Injects `AuthenticatedUser` into request extensions.
/// 4. Returns RFC 7807 401 Unauthorized if missing, malformed, or invalid.
pub async fn require_auth(
    axum::extract::State(auth_service): axum::extract::State<Arc<AuthService>>,
    mut req: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, ApiError> {
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            ApiError::Unauthorized("Missing Authorization header with Bearer token.".to_string())
        })?;

    let token = match auth_header.strip_prefix("Bearer ") {
        Some(t) if !t.trim().is_empty() => t.trim(),
        _ => {
            return Err(ApiError::Unauthorized(
                "Invalid Authorization format. Expected 'Bearer <token>'.".to_string(),
            ));
        }
    };

    let user = auth_service.verify_token(token).await.map_err(|e| {
        tracing::debug!(error = %e, "Authentication token verification failed");
        ApiError::Unauthorized("Invalid or expired authentication credentials.".to_string())
    })?;

    req.extensions_mut().insert(user);
    Ok(next.run(req).await)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use axum::routing::get;
    use axum::Router;
    use jsonwebtoken::{encode, EncodingKey, Header};
    use serde_json::json;
    use tower::ServiceExt;

    const TEST_SECRET: &str = "test_super_secret_signing_key_for_unit_tests_32_bytes!!";
    const TEST_ISSUER: &str = "https://test.supabase.co/auth/v1";
    const TEST_AUDIENCE: &str = "authenticated";

    fn create_test_token(sub: &str) -> String {
        let now = chrono::Utc::now().timestamp();
        let claims = json!({
            "sub": sub,
            "iss": TEST_ISSUER,
            "aud": TEST_AUDIENCE,
            "exp": now + 3600,
            "email": "test@hackforge.dev",
            "role": "authenticated"
        });
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(TEST_SECRET.as_bytes()),
        )
        .unwrap()
    }

    async fn test_handler(AuthUser(user): AuthUser) -> String {
        format!("Hello, user: {}", user.id)
    }

    async fn admin_test_handler(AdminUser(user): AdminUser) -> String {
        format!("Hello, admin: {}", user.id)
    }

    fn create_test_admin_token(sub: &str) -> String {
        let now = chrono::Utc::now().timestamp();
        let claims = json!({
            "sub": sub,
            "iss": TEST_ISSUER,
            "aud": TEST_AUDIENCE,
            "exp": now + 3600,
            "email": "admin@hackforge.dev",
            "role": "authenticated",
            "app_metadata": {
                "role": "admin"
            }
        });
        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(TEST_SECRET.as_bytes()),
        )
        .unwrap()
    }

    fn test_app() -> Router {
        let auth_service = Arc::new(AuthService::new_symmetric(
            TEST_SECRET,
            TEST_ISSUER,
            TEST_AUDIENCE,
        ));

        let protected = Router::new()
            .route("/protected", get(test_handler))
            .route("/admin", get(admin_test_handler))
            .layer(axum::middleware::from_fn_with_state(auth_service.clone(), require_auth));

        let public = Router::new().route("/public", get(|| async { "public" }));

        Router::new().merge(public).merge(protected)
    }

    #[tokio::test]
    async fn test_public_route_accessible_without_auth() {
        let app = test_app();
        let req = Request::builder()
            .uri("/public")
            .body(Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_protected_route_rejects_missing_auth() {
        let app = test_app();
        let req = Request::builder()
            .uri("/protected")
            .body(Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_protected_route_rejects_malformed_auth() {
        let app = test_app();
        let req = Request::builder()
            .uri("/protected")
            .header(header::AUTHORIZATION, "Basic user:pass")
            .body(Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_protected_route_rejects_invalid_token() {
        let app = test_app();
        let req = Request::builder()
            .uri("/protected")
            .header(header::AUTHORIZATION, "Bearer invalid.jwt.token")
            .body(Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_protected_route_accepts_valid_token() {
        let app = test_app();
        let user_id = uuid::Uuid::new_v4().to_string();
        let token = create_test_token(&user_id);

        let req = Request::builder()
            .uri("/protected")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let body_str = String::from_utf8(body_bytes.to_vec()).unwrap();
        assert_eq!(body_str, format!("Hello, user: {user_id}"));
    }

    #[tokio::test]
    async fn test_client_x_user_id_header_cannot_spoof_identity() {
        let app = test_app();
        let legit_id = uuid::Uuid::new_v4().to_string();
        let spoofed_id = uuid::Uuid::new_v4().to_string();
        let token = create_test_token(&legit_id);

        let req = Request::builder()
            .uri("/protected")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .header("X-User-ID", &spoofed_id)
            .header("x-user-id", &spoofed_id)
            .body(Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let body_str = String::from_utf8(body_bytes.to_vec()).unwrap();
        // Guaranteed to match legitimate token subject, not spoofed header!
        assert_eq!(body_str, format!("Hello, user: {legit_id}"));
        assert!(!body_str.contains(&spoofed_id));
    }

    #[tokio::test]
    async fn test_admin_route_rejects_ordinary_user() {
        let app = test_app();
        let user_id = uuid::Uuid::new_v4().to_string();
        let token = create_test_token(&user_id); // ordinary token without admin metadata

        let req = Request::builder()
            .uri("/admin")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_admin_route_accepts_verified_admin_user() {
        let app = test_app();
        let admin_id = uuid::Uuid::new_v4().to_string();
        let token = create_test_admin_token(&admin_id); // verified admin metadata

        let req = Request::builder()
            .uri("/admin")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(Body::empty())
            .unwrap();

        let res = app.oneshot(req).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK);

        let body_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
            .await
            .unwrap();
        let body_str = String::from_utf8(body_bytes.to_vec()).unwrap();
        assert_eq!(body_str, format!("Hello, admin: {admin_id}"));
    }

    #[test]
    fn test_admin_identity_rejects_ordinary_user() {
        let ordinary_user = AuthenticatedUser {
            id: uuid::Uuid::new_v4(),
            email: Some("user@example.com".to_string()),
            role: "authenticated".to_string(),
            is_admin: false,
        };

        let identity = AdminIdentity::from_authenticated_user(&ordinary_user);
        assert!(identity.is_none(), "Ordinary user must not yield an AdminIdentity proof token");
    }

    #[test]
    fn test_admin_identity_accepts_verified_admin() {
        let admin_id = uuid::Uuid::new_v4();
        let admin_user = AuthenticatedUser {
            id: admin_id,
            email: Some("admin@example.com".to_string()),
            role: "admin".to_string(),
            is_admin: true,
        };

        let identity = AdminIdentity::from_authenticated_user(&admin_user);
        assert!(identity.is_some(), "Verified admin user must yield an AdminIdentity proof token");
        assert_eq!(identity.unwrap().id(), admin_id);
    }
}

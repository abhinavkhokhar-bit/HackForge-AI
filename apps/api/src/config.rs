//! Typed application configuration loaded from environment variables.

use domain::Environment;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::str::FromStr;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("Invalid IP address for API_HOST '{0}': {1}")]
    InvalidHost(String, std::net::AddrParseError),

    #[error("Invalid port for API_PORT '{0}': must be between 1 and 65535")]
    InvalidPort(String),

    #[error("Failed to parse APP_ENV: {0}")]
    InvalidEnvironment(#[from] domain::DomainError),

    #[error("Invalid WEB_ORIGIN: '{0}' is not a valid URI")]
    InvalidOrigin(String),

    #[error("Missing required SUPABASE_URL in non-development environment")]
    MissingSupabaseUrl,

    #[error("Invalid SUPABASE_URL '{0}': must start with http:// or https://")]
    InvalidSupabaseUrl(String),

    #[error("Insecure SUPABASE_URL '{0}': non-local endpoints must use HTTPS")]
    InsecureSupabaseUrl(String),

    #[error("Invalid SUPABASE_AUTH_MODE '{0}': must be 'jwks' or 'symmetric'")]
    InvalidAuthMode(String),

    #[error("SUPABASE_JWT_SECRET is required when SUPABASE_AUTH_MODE is 'symmetric'")]
    MissingJwtSecret,
}

/// Explicit verification mode for Supabase Auth JWTs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthMode {
    /// Asymmetric public-key verification via Supabase JWKS endpoint (RS256 / ES256).
    Jwks,
    /// Symmetric shared-secret verification (HS256) via SUPABASE_JWT_SECRET.
    Symmetric,
}

impl AuthMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Jwks => "jwks",
            Self::Symmetric => "symmetric",
        }
    }
}

/// Server, database, and authentication configuration.
#[derive(Clone)]
pub struct AppConfig {
    pub env: Environment,
    pub host: IpAddr,
    pub port: u16,
    pub web_origin: String,
    pub database_url: Option<String>,
    pub database_max_connections: u32,
    pub database_timeout_seconds: u64,
    pub auth_mode: AuthMode,
    pub supabase_url: String,
    pub supabase_jwt_secret: Option<String>,
    pub supabase_jwt_issuer: String,
    pub supabase_jwt_audience: String,
    pub supabase_jwks_cache_ttl_seconds: u64,
}

impl std::fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppConfig")
            .field("env", &self.env)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("web_origin", &self.web_origin)
            .field(
                "database_url",
                &self.database_url.as_ref().map(|_| "[REDACTED]"),
            )
            .field("database_max_connections", &self.database_max_connections)
            .field("database_timeout_seconds", &self.database_timeout_seconds)
            .field("auth_mode", &self.auth_mode)
            .field("supabase_url", &self.supabase_url)
            .field(
                "supabase_jwt_secret",
                &self.supabase_jwt_secret.as_ref().map(|_| "[REDACTED]"),
            )
            .field("supabase_jwt_issuer", &self.supabase_jwt_issuer)
            .field("supabase_jwt_audience", &self.supabase_jwt_audience)
            .field(
                "supabase_jwks_cache_ttl_seconds",
                &self.supabase_jwks_cache_ttl_seconds,
            )
            .finish()
    }
}

impl AppConfig {
    /// Loads and validates configuration from environment variables.
    /// Falls back to secure local development defaults if unset.
    pub fn from_env() -> Result<Self, ConfigError> {
        let env_str = std::env::var("APP_ENV").unwrap_or_else(|_| "development".to_string());
        let env = Environment::from_str(&env_str)?;

        let host_str = std::env::var("API_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let host = host_str
            .parse::<IpAddr>()
            .map_err(|e| ConfigError::InvalidHost(host_str, e))?;

        let port_str = std::env::var("API_PORT").unwrap_or_else(|_| "8080".to_string());
        let port = port_str
            .parse::<u16>()
            .map_err(|_| ConfigError::InvalidPort(port_str))?;

        let web_origin =
            std::env::var("WEB_ORIGIN").unwrap_or_else(|_| "http://localhost:3000".to_string());
        if !web_origin.starts_with("http://") && !web_origin.starts_with("https://") {
            return Err(ConfigError::InvalidOrigin(web_origin));
        }

        let database_url = std::env::var("DATABASE_URL")
            .ok()
            .filter(|s| !s.trim().is_empty());
        let database_max_connections = std::env::var("DATABASE_MAX_CONNECTIONS")
            .ok()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(10);
        let database_timeout_seconds = std::env::var("DATABASE_TIMEOUT_SECONDS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(30);

        // Supabase configuration
        let auth_mode = match std::env::var("SUPABASE_AUTH_MODE").ok().as_deref() {
            None | Some("") | Some("jwks") | Some("asymmetric") => AuthMode::Jwks,
            Some("symmetric") | Some("hs256") => AuthMode::Symmetric,
            Some(other) => return Err(ConfigError::InvalidAuthMode(other.to_string())),
        };

        let supabase_jwt_secret = std::env::var("SUPABASE_JWT_SECRET")
            .ok()
            .filter(|s| !s.trim().is_empty());

        if auth_mode == AuthMode::Symmetric && supabase_jwt_secret.is_none() {
            return Err(ConfigError::MissingJwtSecret);
        }

        let supabase_url = match std::env::var("SUPABASE_URL") {
            Ok(url) if !url.trim().is_empty() => {
                let trimmed = url.trim().trim_end_matches('/').to_string();
                if !trimmed.starts_with("http://") && !trimmed.starts_with("https://") {
                    return Err(ConfigError::InvalidSupabaseUrl(trimmed));
                }
                // Enforce HTTPS for any non-local URL
                let is_local = trimmed.starts_with("http://127.0.0.1")
                    || trimmed.starts_with("http://localhost");
                if env != Environment::Development && !trimmed.starts_with("https://") {
                    return Err(ConfigError::InsecureSupabaseUrl(trimmed));
                }
                if !is_local && !trimmed.starts_with("https://") {
                    return Err(ConfigError::InsecureSupabaseUrl(trimmed));
                }
                trimmed
            }
            _ => {
                if env == Environment::Development {
                    "http://127.0.0.1:54321".to_string()
                } else {
                    return Err(ConfigError::MissingSupabaseUrl);
                }
            }
        };

        let supabase_jwt_issuer = std::env::var("SUPABASE_JWT_ISSUER")
            .unwrap_or_else(|_| format!("{supabase_url}/auth/v1"));

        let supabase_jwt_audience =
            std::env::var("SUPABASE_JWT_AUDIENCE").unwrap_or_else(|_| "authenticated".to_string());

        let supabase_jwks_cache_ttl_seconds = std::env::var("SUPABASE_JWKS_CACHE_TTL_SECONDS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(3600);

        Ok(Self {
            env,
            host,
            port,
            web_origin,
            database_url,
            database_max_connections,
            database_timeout_seconds,
            auth_mode,
            supabase_url,
            supabase_jwt_secret,
            supabase_jwt_issuer,
            supabase_jwt_audience,
            supabase_jwks_cache_ttl_seconds,
        })
    }

    /// Returns the socket address to bind to.
    pub fn socket_addr(&self) -> SocketAddr {
        SocketAddr::new(self.host, self.port)
    }
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            env: Environment::Development,
            host: IpAddr::V4(Ipv4Addr::new(127, 0, 0, 1)),
            port: 8080,
            web_origin: "http://localhost:3000".to_string(),
            database_url: None,
            database_max_connections: 10,
            database_timeout_seconds: 30,
            auth_mode: AuthMode::Jwks,
            supabase_url: "http://127.0.0.1:54321".to_string(),
            supabase_jwt_secret: None,
            supabase_jwt_issuer: "http://127.0.0.1:54321/auth/v1".to_string(),
            supabase_jwt_audience: "authenticated".to_string(),
            supabase_jwks_cache_ttl_seconds: 3600,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = AppConfig::default();
        assert_eq!(
            config.socket_addr(),
            SocketAddr::from(([127, 0, 0, 1], 8080))
        );
        assert_eq!(config.env, Environment::Development);
        assert_eq!(config.web_origin, "http://localhost:3000");
    }
}

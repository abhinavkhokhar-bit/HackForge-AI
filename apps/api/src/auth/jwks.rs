//! JSON Web Key Set (JWKS) discovery, caching, and rotation for Supabase Auth.

use jsonwebtoken::{Algorithm, DecodingKey};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

/// Maximum allowable JWKS response payload size (256 KB) to prevent memory exhaustion DoS.
pub const MAX_JWKS_RESPONSE_BYTES: usize = 262_144;

/// Cooldown window between JWKS network refreshes to prevent request amplification DoS.
pub const REFRESH_COOLDOWN: Duration = Duration::from_secs(10);

/// Error during JWKS retrieval or key parsing.
#[derive(Debug, thiserror::Error)]
pub enum JwksError {
    #[error("Failed to fetch JWKS from endpoint: {0}")]
    FetchError(String),

    #[error("JWKS response exceeded maximum allowable size of {0} bytes")]
    ResponseTooLarge(usize),

    #[error("Failed to parse JWKS JSON: {0}")]
    ParseError(String),

    #[error("Key with kid '{0}' not found in JWKS")]
    KeyNotFound(String),

    #[error("Duplicate kid '{0}' detected in JWKS response")]
    DuplicateKeyId(String),

    #[error("Invalid or unsupported JWK: {0}")]
    InvalidKey(String),

    #[error("JWKS URL is invalid or insecure: {0}")]
    UnsafeUrl(String),
}

/// JWKS representation as returned by Supabase Auth `/.well-known/jwks.json`.
#[derive(Debug, Clone, Deserialize)]
pub struct JwksResponse {
    pub keys: Vec<JwkKey>,
}

/// Individual JSON Web Key item matching RFC 7517.
#[derive(Debug, Clone, Deserialize)]
pub struct JwkKey {
    pub kid: Option<String>,
    pub kty: String,
    pub alg: Option<String>,
    #[serde(rename = "use")]
    pub key_use: Option<String>,
    pub key_ops: Option<Vec<String>>,
    pub n: Option<String>,
    pub e: Option<String>,
    pub x: Option<String>,
    pub y: Option<String>,
    pub crv: Option<String>,
}

/// A validated, cryptographically initialized decoding key paired with its permitted algorithm.
#[derive(Clone)]
pub struct VerifiedJwk {
    pub key: DecodingKey,
    pub alg: Algorithm,
}

/// Pure validation function to parse raw JWK items into verified cryptographic decoding keys.
///
/// Enforces:
/// - Unique, non-empty `kid` values.
/// - Key `use` must be `"sig"` when specified.
/// - `key_ops` must include `"verify"` when specified.
/// - `alg` must be compatible with the key type (`RS256` for RSA, `ES256` for EC).
/// - Symmetric algorithms (`HS*`, `none`) are strictly rejected.
/// - RSA keys must have valid base64url `n` and `e` parameters.
/// - EC keys must use curve `"P-256"` and valid base64url `x` and `y` coordinates.
/// - Malformed or unsupported keys fail closed.
pub fn parse_jwks_keys(keys: Vec<JwkKey>) -> Result<HashMap<String, VerifiedJwk>, JwksError> {
    let mut key_map = HashMap::new();

    for key in keys {
        let kid = match key.kid.as_deref() {
            Some(k) if !k.trim().is_empty() => k.trim().to_string(),
            _ => return Err(JwksError::InvalidKey("JWK missing or empty 'kid'".into())),
        };

        if key_map.contains_key(&kid) {
            return Err(JwksError::DuplicateKeyId(kid));
        }

        // Validate 'use' parameter (RFC 7517 section 4.2)
        if let Some(ref key_use) = key.key_use {
            if key_use != "sig" {
                return Err(JwksError::InvalidKey(format!(
                    "JWK '{kid}' has incompatible 'use': '{key_use}'; expected 'sig'"
                )));
            }
        }

        // Validate 'key_ops' parameter (RFC 7517 section 4.3)
        if let Some(ref ops) = key.key_ops {
            if !ops.iter().any(|op| op == "verify") {
                return Err(JwksError::InvalidKey(format!(
                    "JWK '{kid}' 'key_ops' does not include 'verify'"
                )));
            }
        }

        // Reject symmetric algorithms in asymmetric JWKS
        if let Some(ref alg_str) = key.alg {
            if alg_str == "HS256"
                || alg_str == "HS384"
                || alg_str == "HS512"
                || alg_str.eq_ignore_ascii_case("none")
            {
                return Err(JwksError::InvalidKey(format!(
                    "Incompatible symmetric or insecure algorithm '{alg_str}' in JWKS"
                )));
            }
        }

        match key.kty.as_str() {
            "RSA" => {
                let alg = match key.alg.as_deref() {
                    Some("RS256") | None => Algorithm::RS256,
                    Some(other) => {
                        return Err(JwksError::InvalidKey(format!(
                            "JWK '{kid}' RSA key has incompatible alg '{other}'; expected 'RS256'"
                        )));
                    }
                };

                let n = key
                    .n
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| {
                        JwksError::InvalidKey(format!("JWK '{kid}' RSA key missing modulus 'n'"))
                    })?;
                let e = key
                    .e
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| {
                        JwksError::InvalidKey(format!("JWK '{kid}' RSA key missing exponent 'e'"))
                    })?;

                let decoding_key = DecodingKey::from_rsa_components(n, e).map_err(|err| {
                    JwksError::InvalidKey(format!("JWK '{kid}' invalid RSA parameters: {err}"))
                })?;

                key_map.insert(
                    kid,
                    VerifiedJwk {
                        key: decoding_key,
                        alg,
                    },
                );
            }
            "EC" => {
                let crv = key.crv.as_deref().ok_or_else(|| {
                    JwksError::InvalidKey(format!("JWK '{kid}' EC key missing curve 'crv'"))
                })?;
                if crv != "P-256" {
                    return Err(JwksError::InvalidKey(format!(
                        "JWK '{kid}' EC key has unsupported curve '{crv}'; expected 'P-256'"
                    )));
                }

                let alg = match key.alg.as_deref() {
                    Some("ES256") | None => Algorithm::ES256,
                    Some(other) => {
                        return Err(JwksError::InvalidKey(format!(
                            "JWK '{kid}' EC key has incompatible alg '{other}'; expected 'ES256'"
                        )));
                    }
                };

                let x = key
                    .x
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| {
                        JwksError::InvalidKey(format!("JWK '{kid}' EC key missing coordinate 'x'"))
                    })?;
                let y = key
                    .y
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .ok_or_else(|| {
                        JwksError::InvalidKey(format!("JWK '{kid}' EC key missing coordinate 'y'"))
                    })?;

                let decoding_key = DecodingKey::from_ec_components(x, y).map_err(|err| {
                    JwksError::InvalidKey(format!("JWK '{kid}' invalid EC parameters: {err}"))
                })?;

                key_map.insert(
                    kid,
                    VerifiedJwk {
                        key: decoding_key,
                        alg,
                    },
                );
            }
            other => {
                return Err(JwksError::InvalidKey(format!(
                    "JWK '{kid}' has unsupported key type '{other}'"
                )));
            }
        }
    }

    Ok(key_map)
}

struct CacheEntry {
    keys: HashMap<String, VerifiedJwk>,
    fetched_at: Instant,
}

/// Thread-safe cached JWKS provider.
#[derive(Clone)]
pub struct JwksClient {
    jwks_url: String,
    cache_ttl: Duration,
    http_client: reqwest::Client,
    cache: Arc<RwLock<Option<CacheEntry>>>,
    last_refresh_attempt: Arc<RwLock<Option<Instant>>>,
}

impl JwksClient {
    /// Creates a new JWKS client for the given validated Supabase URL.
    ///
    /// Requires HTTPS for all external endpoints. HTTP is strictly limited to
    /// local loopback addresses (127.0.0.1, localhost) when `allow_http` is true.
    pub fn new(
        supabase_url: &str,
        cache_ttl_seconds: u64,
        allow_http: bool,
    ) -> Result<Self, JwksError> {
        let trimmed = supabase_url.trim().trim_end_matches('/');

        let is_https = trimmed.starts_with("https://");
        let is_loopback =
            trimmed.starts_with("http://127.0.0.1") || trimmed.starts_with("http://localhost");

        if !is_https && !(allow_http && is_loopback) {
            return Err(JwksError::UnsafeUrl(format!(
                "Insecure JWKS endpoint: '{trimmed}'. External endpoints must use HTTPS."
            )));
        }

        let jwks_url = format!("{trimmed}/auth/v1/.well-known/jwks.json");

        // Hardened HTTP client:
        // - Disabled redirects (Policy::none()) prevents SSRF redirect attacks
        // - Bounded connect and request timeouts
        let http_client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(5))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|e| JwksError::FetchError(e.to_string()))?;

        Ok(Self {
            jwks_url,
            cache_ttl: Duration::from_secs(cache_ttl_seconds),
            http_client,
            cache: Arc::new(RwLock::new(None)),
            last_refresh_attempt: Arc::new(RwLock::new(None)),
        })
    }

    /// Constructs a JwksClient with an injected custom HTTP client (primarily for testing with mocks).
    pub fn new_with_client(
        jwks_url: String,
        cache_ttl_seconds: u64,
        http_client: reqwest::Client,
    ) -> Self {
        Self {
            jwks_url,
            cache_ttl: Duration::from_secs(cache_ttl_seconds),
            http_client,
            cache: Arc::new(RwLock::new(None)),
            last_refresh_attempt: Arc::new(RwLock::new(None)),
        }
    }

    /// Retrieves the verified decoding key and expected algorithm for the specified `kid`.
    pub async fn get_key(&self, kid: &str) -> Result<VerifiedJwk, JwksError> {
        // Fast path: check valid cached key
        {
            let cache_read = self.cache.read().await;
            if let Some(entry) = cache_read.as_ref() {
                if entry.fetched_at.elapsed() < self.cache_ttl {
                    if let Some(verified) = entry.keys.get(kid) {
                        return Ok(verified.clone());
                    }
                }
            }
        }

        // Cache miss, expired, or unknown kid: attempt a single refresh
        self.refresh().await?;

        // Second lookup after refresh
        let cache_read = self.cache.read().await;
        if let Some(entry) = cache_read.as_ref() {
            if let Some(verified) = entry.keys.get(kid) {
                return Ok(verified.clone());
            }
        }

        Err(JwksError::KeyNotFound(kid.to_string()))
    }

    /// Fetches the JWKS from the configured endpoint and updates the cache.
    /// Throttled by `REFRESH_COOLDOWN` to prevent request amplification attacks.
    pub async fn refresh(&self) -> Result<(), JwksError> {
        // Enforce refresh cooldown throttle
        {
            let mut last_attempt = self.last_refresh_attempt.write().await;
            if let Some(instant) = *last_attempt {
                if instant.elapsed() < REFRESH_COOLDOWN {
                    tracing::debug!(
                        elapsed = ?instant.elapsed(),
                        cooldown = ?REFRESH_COOLDOWN,
                        "Skipping JWKS network refresh: within cooldown window"
                    );
                    return Ok(());
                }
            }
            *last_attempt = Some(Instant::now());
        }

        tracing::debug!(url = %self.jwks_url, "Fetching JWKS public keys from Supabase");

        let response = self
            .http_client
            .get(&self.jwks_url)
            .send()
            .await
            .map_err(|e| JwksError::FetchError(format!("HTTP request failed: {e}")))?;

        let status = response.status();
        if !status.is_success() {
            return Err(JwksError::FetchError(format!(
                "JWKS endpoint returned HTTP status {status}"
            )));
        }

        // Enforce maximum response body size
        if let Some(content_len) = response.content_length() {
            if content_len > MAX_JWKS_RESPONSE_BYTES as u64 {
                return Err(JwksError::ResponseTooLarge(MAX_JWKS_RESPONSE_BYTES));
            }
        }

        let body_bytes = response
            .bytes()
            .await
            .map_err(|e| JwksError::FetchError(format!("Failed to read response body: {e}")))?;

        if body_bytes.len() > MAX_JWKS_RESPONSE_BYTES {
            return Err(JwksError::ResponseTooLarge(MAX_JWKS_RESPONSE_BYTES));
        }

        let jwks: JwksResponse = serde_json::from_slice(&body_bytes)
            .map_err(|e| JwksError::ParseError(e.to_string()))?;

        let key_map = parse_jwks_keys(jwks.keys)?;

        let mut cache_write = self.cache.write().await;
        *cache_write = Some(CacheEntry {
            keys: key_map,
            fetched_at: Instant::now(),
        });

        tracing::info!("JWKS cache refreshed successfully");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_jwks_url_validation_enforces_https() {
        let res = JwksClient::new("http://example.supabase.co", 3600, false);
        assert!(res.is_err(), "Must reject insecure remote HTTP URL");

        let res_remote_allow = JwksClient::new("http://example.supabase.co", 3600, true);
        assert!(
            res_remote_allow.is_err(),
            "Must reject insecure remote HTTP even with allow_http"
        );

        let res_https = JwksClient::new("https://example.supabase.co", 3600, false);
        assert!(res_https.is_ok());

        let res_local_http = JwksClient::new("http://127.0.0.1:54321", 3600, true);
        assert!(res_local_http.is_ok());

        let res_local_strict = JwksClient::new("http://127.0.0.1:54321", 3600, false);
        assert!(res_local_strict.is_err());
    }

    #[test]
    fn test_parse_jwks_valid_rsa_key() {
        // Valid 2048-bit RSA test components
        let key = JwkKey {
            kid: Some("rsa-key-1".into()),
            kty: "RSA".into(),
            alg: Some("RS256".into()),
            key_use: Some("sig".into()),
            key_ops: Some(vec!["verify".into()]),
            n: Some("u1WPE6GywuzdsmGwOvUw260Bp62RpkUl78nyM00_wSWgO6alZRxqh60JJ9gLtMBEtFrbqjd4QVeqAJtw61-gWq4BgVDn77qh_O4G0stYTq4o2l0Et0i-g3eU1i1oo97z3gdsScTrbb8L5UAK0HyS8htPTwa1nKFxlqSPU5Nq44zPQpMQw_tDaUmsZ6WKEGHjGlw236Dq_25Y70G4rLTIaV0lTqV3XJ1Z_lKx0_b2Y_Hk2Wk6dAAAAAAAAAAAAAAA".into()),
            e: Some("AQAB".into()),
            x: None,
            y: None,
            crv: None,
        };

        let result = parse_jwks_keys(vec![key]);
        assert!(
            result.is_ok(),
            "Valid RSA JWK must be accepted: {:?}",
            result.err()
        );
        let map = result.unwrap();
        assert!(map.contains_key("rsa-key-1"));
        assert_eq!(map.get("rsa-key-1").unwrap().alg, Algorithm::RS256);
    }

    #[test]
    fn test_parse_jwks_valid_ec_p256_key() {
        let key = JwkKey {
            kid: Some("ec-key-1".into()),
            kty: "EC".into(),
            alg: Some("ES256".into()),
            key_use: Some("sig".into()),
            key_ops: Some(vec!["verify".into()]),
            n: None,
            e: None,
            x: Some("f83OJ3D2xFNTLKEfuecgxJYFH4Wh5mgx5cAUsMAJYFo".into()),
            y: Some("x_daQjjUz3-nDdn6vSDN79HM-aOtYDBGqUQQo6l55EI".into()),
            crv: Some("P-256".into()),
        };

        let result = parse_jwks_keys(vec![key]);
        assert!(
            result.is_ok(),
            "Valid EC P-256 JWK must be accepted: {:?}",
            result.err()
        );
        let map = result.unwrap();
        assert!(map.contains_key("ec-key-1"));
        assert_eq!(map.get("ec-key-1").unwrap().alg, Algorithm::ES256);
    }

    #[test]
    fn test_parse_jwks_missing_or_empty_kid() {
        let missing_kid = JwkKey {
            kid: None,
            kty: "RSA".into(),
            alg: Some("RS256".into()),
            key_use: Some("sig".into()),
            key_ops: None,
            n: Some("AQAB".into()),
            e: Some("AQAB".into()),
            x: None,
            y: None,
            crv: None,
        };
        assert!(parse_jwks_keys(vec![missing_kid]).is_err());

        let empty_kid = JwkKey {
            kid: Some("   ".into()),
            kty: "RSA".into(),
            alg: Some("RS256".into()),
            key_use: Some("sig".into()),
            key_ops: None,
            n: Some("AQAB".into()),
            e: Some("AQAB".into()),
            x: None,
            y: None,
            crv: None,
        };
        assert!(parse_jwks_keys(vec![empty_kid]).is_err());
    }

    #[test]
    fn test_parse_jwks_duplicate_kid() {
        let key1 = JwkKey {
            kid: Some("dup-id".into()),
            kty: "RSA".into(),
            alg: Some("RS256".into()),
            key_use: Some("sig".into()),
            key_ops: None,
            n: Some("AQAB".into()),
            e: Some("AQAB".into()),
            x: None,
            y: None,
            crv: None,
        };
        let key2 = key1.clone();
        assert!(parse_jwks_keys(vec![key1, key2]).is_err());
    }

    #[test]
    fn test_parse_jwks_missing_rsa_parameters() {
        let missing_n = JwkKey {
            kid: Some("rsa-no-n".into()),
            kty: "RSA".into(),
            alg: Some("RS256".into()),
            key_use: Some("sig".into()),
            key_ops: None,
            n: None,
            e: Some("AQAB".into()),
            x: None,
            y: None,
            crv: None,
        };
        assert!(parse_jwks_keys(vec![missing_n]).is_err());

        let missing_e = JwkKey {
            kid: Some("rsa-no-e".into()),
            kty: "RSA".into(),
            alg: Some("RS256".into()),
            key_use: Some("sig".into()),
            key_ops: None,
            n: Some("AQAB".into()),
            e: None,
            x: None,
            y: None,
            crv: None,
        };
        assert!(parse_jwks_keys(vec![missing_e]).is_err());
    }

    #[test]
    fn test_parse_jwks_missing_ec_parameters() {
        let missing_x = JwkKey {
            kid: Some("ec-no-x".into()),
            kty: "EC".into(),
            alg: Some("ES256".into()),
            key_use: Some("sig".into()),
            key_ops: None,
            n: None,
            e: None,
            x: None,
            y: Some("AQAB".into()),
            crv: Some("P-256".into()),
        };
        assert!(parse_jwks_keys(vec![missing_x]).is_err());

        let missing_crv = JwkKey {
            kid: Some("ec-no-crv".into()),
            kty: "EC".into(),
            alg: Some("ES256".into()),
            key_use: Some("sig".into()),
            key_ops: None,
            n: None,
            e: None,
            x: Some("AQAB".into()),
            y: Some("AQAB".into()),
            crv: None,
        };
        assert!(parse_jwks_keys(vec![missing_crv]).is_err());
    }

    #[test]
    fn test_parse_jwks_unsupported_ec_curve() {
        let p384_key = JwkKey {
            kid: Some("ec-p384".into()),
            kty: "EC".into(),
            alg: Some("ES256".into()),
            key_use: Some("sig".into()),
            key_ops: None,
            n: None,
            e: None,
            x: Some("AQAB".into()),
            y: Some("AQAB".into()),
            crv: Some("P-384".into()), // Unsupported curve
        };
        assert!(parse_jwks_keys(vec![p384_key]).is_err());
    }

    #[test]
    fn test_parse_jwks_unsupported_kty() {
        let oct_key = JwkKey {
            kid: Some("oct-key".into()),
            kty: "oct".into(),
            alg: Some("HS256".into()),
            key_use: Some("sig".into()),
            key_ops: None,
            n: None,
            e: None,
            x: None,
            y: None,
            crv: None,
        };
        assert!(parse_jwks_keys(vec![oct_key]).is_err());
    }

    #[test]
    fn test_parse_jwks_incompatible_algorithm() {
        let hs256_key = JwkKey {
            kid: Some("bad-alg".into()),
            kty: "RSA".into(),
            alg: Some("HS256".into()),
            key_use: Some("sig".into()),
            key_ops: None,
            n: Some("AQAB".into()),
            e: Some("AQAB".into()),
            x: None,
            y: None,
            crv: None,
        };
        assert!(parse_jwks_keys(vec![hs256_key]).is_err());

        let alg_mismatch = JwkKey {
            kid: Some("alg-mismatch".into()),
            kty: "RSA".into(),
            alg: Some("ES256".into()), // RSA key claiming ES256
            key_use: Some("sig".into()),
            key_ops: None,
            n: Some("AQAB".into()),
            e: Some("AQAB".into()),
            x: None,
            y: None,
            crv: None,
        };
        assert!(parse_jwks_keys(vec![alg_mismatch]).is_err());
    }

    #[test]
    fn test_parse_jwks_incompatible_use_and_key_ops() {
        let enc_use = JwkKey {
            kid: Some("enc-key".into()),
            kty: "RSA".into(),
            alg: Some("RS256".into()),
            key_use: Some("enc".into()), // Must be "sig"
            key_ops: None,
            n: Some("AQAB".into()),
            e: Some("AQAB".into()),
            x: None,
            y: None,
            crv: None,
        };
        assert!(parse_jwks_keys(vec![enc_use]).is_err());

        let bad_ops = JwkKey {
            kid: Some("bad-ops".into()),
            kty: "RSA".into(),
            alg: Some("RS256".into()),
            key_use: Some("sig".into()),
            key_ops: Some(vec!["encrypt".into()]), // Missing "verify"
            n: Some("AQAB".into()),
            e: Some("AQAB".into()),
            x: None,
            y: None,
            crv: None,
        };
        assert!(parse_jwks_keys(vec![bad_ops]).is_err());
    }
}

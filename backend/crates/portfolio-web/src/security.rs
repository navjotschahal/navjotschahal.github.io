//! Admin authentication: a single bearer token.
//!
//! Only the token's SHA-256 hash is configured on the server, so a leaked
//! config file or environment dump does not reveal the token itself.
//! Comparison is constant-time.

use axum::extract::{Request, State};
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::Response;
use secrecy::{ExposeSecret, SecretString};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::error::ApiError;
use crate::state::AppState;

pub struct AdminAuth {
    token_sha256: Option<[u8; 32]>,
}

impl std::fmt::Debug for AdminAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AdminAuth")
            .field("enabled", &self.token_sha256.is_some())
            .finish()
    }
}

#[derive(Debug, thiserror::Error)]
#[error("admin token hash must be 64 hexadecimal characters (a SHA-256 digest)")]
pub struct InvalidTokenHash;

impl AdminAuth {
    /// `hash_hex` is the configured `web.admin_token_sha256`.
    pub fn from_config(hash_hex: Option<&SecretString>) -> Result<Self, InvalidTokenHash> {
        let token_sha256 = match hash_hex {
            None => None,
            Some(secret) => {
                let bytes = hex::decode(secret.expose_secret().trim()).map_err(|_| InvalidTokenHash)?;
                Some(<[u8; 32]>::try_from(bytes.as_slice()).map_err(|_| InvalidTokenHash)?)
            }
        };
        Ok(Self { token_sha256 })
    }

    pub fn disabled() -> Self {
        Self { token_sha256: None }
    }

    pub fn is_enabled(&self) -> bool {
        self.token_sha256.is_some()
    }

    pub fn verify(&self, token: &str) -> bool {
        match &self.token_sha256 {
            Some(expected) => {
                let actual = Sha256::digest(token.as_bytes());
                bool::from(actual.as_slice().ct_eq(expected.as_slice()))
            }
            None => false,
        }
    }
}

/// Hex SHA-256 of a token, as stored in `web.admin_token_sha256`.
pub fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}

/// Middleware guarding every `/api/v1/admin/...` route.
pub async fn require_admin(
    State(state): State<AppState>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let token = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::trim);

    match token {
        Some(token) if state.auth.verify(token) => Ok(next.run(request).await),
        _ => {
            tracing::warn!(path = %request.uri().path(), "rejected admin request");
            Err(ApiError::Unauthorized)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_only_the_configured_token() {
        let hash = SecretString::from(hash_token("s3cret"));
        let auth = AdminAuth::from_config(Some(&hash)).unwrap();
        assert!(auth.verify("s3cret"));
        assert!(!auth.verify("s3cret "));
        assert!(!auth.verify(""));
    }

    #[test]
    fn disabled_auth_rejects_everything() {
        assert!(!AdminAuth::disabled().verify("anything"));
        assert!(!AdminAuth::from_config(None).unwrap().is_enabled());
    }

    #[test]
    fn rejects_malformed_hashes() {
        for bad in ["", "abc", &"z".repeat(64)] {
            assert!(AdminAuth::from_config(Some(&SecretString::from(bad))).is_err());
        }
    }
}

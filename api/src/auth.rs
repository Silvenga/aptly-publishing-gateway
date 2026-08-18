use crate::config::ApiKey;
use crate::error::ApiError;
use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::Response;
use globset::{Glob, GlobMatcher};
use std::sync::Arc;
use subtle::ConstantTimeEq;

#[derive(Debug, Clone)]
pub struct AuthScope {
    pub matcher: GlobMatcher,
}

#[derive(Debug, Clone)]
pub struct AuthState {
    keys: Arc<[ApiKey]>,
}

impl AuthState {
    pub fn new(keys: Vec<ApiKey>) -> Result<Self, globset::Error> {
        for key in &keys {
            let _ = Glob::new(&key.scope)?;
        }
        Ok(AuthState { keys: keys.into() })
    }
}

pub async fn require_auth(
    State(state): State<AuthState>,
    mut request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = extract_bearer(&request)?;
    let distribution = extract_distribution(&request);

    for key in state.keys.iter() {
        if token.ct_eq(key.key.as_bytes()).unwrap_u8() == 1 {
            let matcher = Glob::new(&key.scope)
                .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
                .compile_matcher();
            if let Some(dist) = &distribution {
                if !matcher.is_match(dist) {
                    return Err(status_for(&ApiError::ScopeDenied));
                }
            }
            request.extensions_mut().insert(AuthScope { matcher });
            return Ok(next.run(request).await);
        }
    }

    Err(status_for(&ApiError::InvalidKey))
}

fn extract_bearer(request: &Request) -> Result<&[u8], StatusCode> {
    let header = request
        .headers()
        .get(AUTHORIZATION)
        .ok_or(status_for(&ApiError::MissingAuth))?
        .to_str()
        .map_err(|_| status_for(&ApiError::InvalidScheme))?;
    let token = header
        .strip_prefix("Bearer ")
        .ok_or(status_for(&ApiError::InvalidScheme))?;
    Ok(token.as_bytes())
}

fn extract_distribution(request: &Request) -> Option<String> {
    request
        .headers()
        .get("X-Distribution")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_owned())
}

fn status_for(error: &ApiError) -> StatusCode {
    match error {
        ApiError::MissingAuth | ApiError::InvalidScheme | ApiError::InvalidKey => {
            StatusCode::UNAUTHORIZED
        }
        ApiError::ScopeDenied => StatusCode::FORBIDDEN,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ApiKey;

    #[test]
    fn when_keys_have_valid_globs_then_state_builds() {
        let keys = vec![
            ApiKey {
                key: "k1".to_owned(),
                scope: "*".to_owned(),
            },
            ApiKey {
                key: "k2".to_owned(),
                scope: "staging/*".to_owned(),
            },
        ];
        let state = AuthState::new(keys);
        assert!(state.is_ok());
        assert_eq!(state.unwrap().keys.len(), 2);
    }

    #[test]
    fn when_key_has_invalid_glob_then_state_fails() {
        let keys = vec![ApiKey {
            key: "k1".to_owned(),
            scope: "[invalid".to_owned(),
        }];
        assert!(AuthState::new(keys).is_err());
    }
}

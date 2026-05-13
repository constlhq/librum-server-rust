use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
    middleware::Next,
    response::{IntoResponse, Response},
};
use common::AppConfig;
use std::sync::Arc;

/// Extracted authenticated user email from JWT Bearer token.
/// Uses request extensions populated by JWT middleware.
#[derive(Debug, Clone)]
pub struct AuthUser(pub String);

impl AuthUser {
    pub fn email(&self) -> &str {
        &self.0
    }
}

impl IntoResponse for AuthUser {
    fn into_response(self) -> Response {
        (StatusCode::OK, self.0).into_response()
    }
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = common::AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        parts
            .extensions
            .get::<String>()
            .cloned()
            .map(AuthUser)
            .ok_or_else(|| common::AppError::Common {
                status: StatusCode::UNAUTHORIZED,
                message: "Not authenticated".into(),
                code: 1,
            })
    }
}

/// Tower middleware that validates JWT on every request.
/// Skips paths that don't need auth (login, register, etc.).
/// Stores the email from validated JWT into request extensions.
pub async fn jwt_middleware(
    mut req: axum::extract::Request,
    next: Next,
) -> Result<Response, Response> {
    let path = req.uri().path().to_string();

    // Paths that skip JWT validation
    let skip_auth = path == "/authentication/register"
        || path == "/authentication/login"
        || path.starts_with("/authentication/confirmEmail")
        || path.starts_with("/authentication/checkIfEmailConfirmed")
        || path.starts_with("/user/forgotPassword")
        || path.starts_with("/appinfo/");

    if skip_auth {
        tracing::info!(%path, "auth skipped");
        return Ok(next.run(req).await);
    }

    // Extract token string (clone to release borrow before extensions_mut)
    let token_str: Option<String> = req
        .headers()
        .get("Authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|s| s.to_string());

    // Read config
    let cfg = req.extensions().get::<Arc<AppConfig>>().cloned();

    match token_str {
        Some(token) => {
            if let Some(cfg) = cfg {
                match crate::auth::validate_jwt(&token, &cfg.jwt_key, &cfg.jwt_issuer) {
                    Ok(claims) => {
                        req.extensions_mut().insert(claims.sub);
                    }
                    Err(e) => {
                        tracing::warn!(error = %e, %path, "jwt validation failed");
                        return Err(common::AppError::Common {
                            status: StatusCode::UNAUTHORIZED,
                            message: "Invalid or expired token".into(),
                            code: 1,
                        }
                        .into_response());
                    }
                }
            } else {
                req.extensions_mut().insert(token);
            }
        }
        None => {
            tracing::warn!(%path, "no Authorization header");
            return Err(common::AppError::Common {
                status: StatusCode::UNAUTHORIZED,
                message: "Missing Authorization header".into(),
                code: 1,
            }
            .into_response());
        }
    }

    Ok(next.run(req).await)
}

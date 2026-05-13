use axum::{Json, http::StatusCode, response::IntoResponse};
use serde::Serialize;

/// All error codes the client understands (from error_code.hpp).
/// The response body is `{ "message": "...", "code": N }` — no `status` field.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{message}")]
    Common {
        status: StatusCode,
        message: String,
        code: i32,
    },
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Internal(String),
}

#[derive(Serialize)]
struct ErrorBody {
    message: String,
    code: i32,
}

impl IntoResponse for AppError {
    fn into_response(self) -> axum::response::Response {
        let (status, message, code) = match self {
            AppError::Common {
                status,
                message,
                code,
            } => (status, message, code),
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg, 1),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg, 4),
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg, 0),
        };
        let body = ErrorBody { message, code };
        (status, Json(body)).into_response()
    }
}

// Convenience constructors matching client error codes
impl AppError {
    pub fn unknown(msg: impl Into<String>) -> Self {
        Self::Common {
            status: StatusCode::BAD_REQUEST,
            message: msg.into(),
            code: 0,
        }
    }

    pub fn email_or_password_wrong() -> Self {
        Self::Common {
            status: StatusCode::UNAUTHORIZED,
            message: "Invalid email or password".into(),
            code: 1,
        }
    }

    pub fn user_with_email_exists() -> Self {
        Self::Common {
            status: StatusCode::BAD_REQUEST,
            message: "A user with this email already exists".into(),
            code: 2,
        }
    }

    pub fn invalid_data(msg: impl Into<String>) -> Self {
        Self::Common {
            status: StatusCode::BAD_REQUEST,
            message: msg.into(),
            code: 3,
        }
    }

    pub fn no_book_with_id() -> Self {
        Self::Common {
            status: StatusCode::NOT_FOUND,
            message: "No book with this id was found".into(),
            code: 4,
        }
    }

    pub fn insufficient_storage() -> Self {
        Self::Common {
            status: StatusCode::UPGRADE_REQUIRED,
            message: "Insufficient book storage space".into(),
            code: 5,
        }
    }

    pub fn tag_name_exists() -> Self {
        Self::Common {
            status: StatusCode::BAD_REQUEST,
            message: "A tag with this name already exists".into(),
            code: 6,
        }
    }

    pub fn no_tag_with_name() -> Self {
        Self::Common {
            status: StatusCode::NOT_FOUND,
            message: "No tag with this name exists".into(),
            code: 7,
        }
    }

    pub fn user_does_not_exist() -> Self {
        Self::Common {
            status: StatusCode::NOT_FOUND,
            message: "User does not exist".into(),
            code: 17,
        }
    }

    pub fn account_not_confirmed() -> Self {
        Self::Common {
            status: StatusCode::UNAUTHORIZED,
            message: "Account is not confirmed yet".into(),
            code: 18,
        }
    }

    pub fn too_many_requests() -> Self {
        Self::Common {
            status: StatusCode::TOO_MANY_REQUESTS,
            message: "Too many requests".into(),
            code: 19,
        }
    }

    pub fn ai_limit_reached() -> Self {
        Self::Common {
            status: StatusCode::TOO_MANY_REQUESTS,
            message: "AI explanation limit reached for today".into(),
            code: 20,
        }
    }

    pub fn ai_request_too_long() -> Self {
        Self::Common {
            status: StatusCode::BAD_REQUEST,
            message: "AI request text too long".into(),
            code: 21,
        }
    }

    pub fn no_root_folder() -> Self {
        Self::Common {
            status: StatusCode::NOT_FOUND,
            message: "User has no root folder".into(),
            code: 22,
        }
    }

    pub fn name_too_short() -> Self {
        Self::Common {
            status: StatusCode::BAD_REQUEST,
            message: "Name is too short".into(),
            code: 23,
        }
    }

    pub fn name_too_long() -> Self {
        Self::Common {
            status: StatusCode::BAD_REQUEST,
            message: "Name is too long".into(),
            code: 24,
        }
    }

    pub fn automatic_login_failed() -> Self {
        Self::Common {
            status: StatusCode::UNAUTHORIZED,
            message: "Automatic login failed".into(),
            code: 25,
        }
    }
}

mod auth;
mod book;
mod tag;
mod user;

pub use infra::auth::{LoginRequest, RegisterRequest};
pub use book::{BookRequest, DeleteBooksRequest};
pub use tag::TagRequest;
pub use user::{ChangePasswordRequest, JsonPatchOp, UserPatchRequest};

mod response;

use diesel::result::Error as DieselError;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("database error")]
    Database(#[from] DieselError),

    #[error("unauthorized")]
    Unauthorized,

    #[error("service unavailable: {0}")]
    ServiceUnavailable(String),

    #[error("not found")]
    NotFound,

    #[error("method not allowed")]
    MethodNotAllowed,

    #[error("internal server error")]
    Internal,
}

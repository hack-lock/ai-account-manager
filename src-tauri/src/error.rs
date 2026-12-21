use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Invalid input: {0}")]
    Validation(String),

    #[error("Provider '{0}' is not enabled in this version.")]
    ProviderDisabled(String),

    #[error("Account not found.")]
    NotFound,

    #[error("{tier} tier limit reached ({current} / {max} accounts). Remove an account or upgrade to add more.")]
    AccountLimitReached {
        tier: String,
        current: i64,
        max: i64,
    },

    #[error("Database error: {0}")]
    Database(String),

    #[error("Could not protect local setting: {0}")]
    Crypto(String),

    #[error("Could not remove account profile data: {0}")]
    WipeFailed(String),

    #[error("Application is locked. Enter the access key to continue.")]
    Locked,

    #[error("Internal error.")]
    Internal(String),
}

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        Self::Database(err.to_string())
    }
}

#[derive(Debug, Serialize)]
pub struct IpcError {
    pub code: &'static str,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tier: Option<String>,
}

impl From<AppError> for IpcError {
    fn from(err: AppError) -> Self {
        match err {
            AppError::Validation(msg) => Self {
                code: "VALIDATION",
                message: msg,
                current: None,
                max: None,
                tier: None,
            },
            AppError::ProviderDisabled(_) => Self {
                code: "PROVIDER_DISABLED",
                message: err.to_string(),
                current: None,
                max: None,
                tier: None,
            },
            AppError::NotFound => Self {
                code: "NOT_FOUND",
                message: err.to_string(),
                current: None,
                max: None,
                tier: None,
            },
            AppError::AccountLimitReached {
                ref tier,
                current,
                max,
            } => Self {
                code: "ACCOUNT_LIMIT_REACHED",
                message: err.to_string(),
                current: Some(current),
                max: Some(max),
                tier: Some(tier.clone()),
            },
            AppError::Database(_) => Self {
                code: "DATABASE",
                message: "A local database operation failed.".to_string(),
                current: None,
                max: None,
                tier: None,
            },
            AppError::Crypto(_) => Self {
                code: "CRYPTO",
                message: "Could not securely access local settings.".to_string(),
                current: None,
                max: None,
                tier: None,
            },
            AppError::WipeFailed(msg) => Self {
                code: "WIPE_FAILED",
                message: msg,
                current: None,
                max: None,
                tier: None,
            },
            AppError::Locked => Self {
                code: "APP_LOCKED",
                message: err.to_string(),
                current: None,
                max: None,
                tier: None,
            },
            AppError::Internal(_) => Self {
                code: "INTERNAL",
                message: "An unexpected error occurred.".to_string(),
                current: None,
                max: None,
                tier: None,
            },
        }
    }
}

pub type AppResult<T> = Result<T, AppError>;

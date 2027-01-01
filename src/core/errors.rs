//! Core error types for the streaming platform

use thiserror::Error;

/// Main application error type
#[derive(Error, Debug)]
pub enum AppError {
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("Authentication error: {0}")]
    Auth(#[from] AuthError),

    #[error("Database error: {0}")]
    Database(#[from] DatabaseError),

    #[error("Streaming error: {0}")]
    Streaming(#[from] StreamingError),

    #[error("Network error: {0}")]
    Network(#[from] NetworkError),

    #[error("UI error: {0}")]
    Ui(#[from] UiError),

    #[error("Storage error: {0}")]
    Storage(#[from] StorageError),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error("Not implemented: {0}")]
    NotImplemented(String),
}

pub type AppResult<T> = Result<T, AppError>;

/// Configuration errors
#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Missing required configuration: {0}")]
    Missing(String),

    #[error("Invalid configuration value: {0}")]
    Invalid(String),

    #[error("Configuration file not found: {0}")]
    NotFound(String),

    #[error("Failed to parse configuration: {0}")]
    Parse(#[from] toml::de::Error),

    #[error("Environment variable not set: {0}")]
    EnvVar(String),
}

/// Authentication errors
#[derive(Error, Debug)]
pub enum AuthError {
    #[error("Invalid credentials")]
    InvalidCredentials,

    #[error("User not found")]
    UserNotFound,

    #[error("Email already in use")]
    EmailAlreadyInUse,

    #[error("Weak password")]
    WeakPassword,

    #[error("Invalid email format")]
    InvalidEmail,

    #[error("Session expired")]
    SessionExpired,

    #[error("Token refresh failed: {0}")]
    TokenRefreshFailed(String),

    #[error("OAuth error: {0}")]
    OAuth(String),

    #[error("Google sign-in failed: {0}")]
    GoogleSignInFailed(String),

    #[error("Email verification required")]
    EmailVerificationRequired,

    #[error("Too many requests. Try again later")]
    TooManyRequests,

    #[error("Network error during auth: {0}")]
    Network(String),

    #[error("Firebase API error: {code} - {message}")]
    FirebaseApi { code: String, message: String },

    #[error("Keychain error: {0}")]
    Keychain(String),

    #[error("Invalid token")]
    InvalidToken,

    #[error("Permission denied")]
    PermissionDenied,
}

/// Database (Firestore) errors
#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("Document not found: {0}")]
    NotFound(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Document already exists: {0}")]
    AlreadyExists(String),

    #[error("Invalid query: {0}")]
    InvalidQuery(String),

    #[error("Firestore API error: {code} - {message}")]
    FirestoreApi { code: String, message: String },

    #[error("Network error: {0}")]
    Network(String),

    #[error("Offline: no cached data available")]
    Offline,

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Invalid document ID: {0}")]
    InvalidDocumentId(String),
}

/// Streaming/Player errors
#[derive(Error, Debug)]
pub enum StreamingError {
    #[error("GStreamer initialization failed: {0}")]
    GStreamerInit(String),

    #[error("Pipeline creation failed: {0}")]
    PipelineCreation(String),

    #[error("Unsupported media format: {0}")]
    UnsupportedFormat(String),

    #[error("Media source not found: {0}")]
    SourceNotFound(String),

    #[error("Playback failed: {0}")]
    PlaybackFailed(String),

    #[error("Seek failed: {0}")]
    SeekFailed(String),

    #[error("Subtitle error: {0}")]
    Subtitle(String),

    #[error("Audio track error: {0}")]
    AudioTrack(String),

    #[error("Video sink error: {0}")]
    VideoSink(String),

    #[error("Hardware acceleration not available: {0}")]
    HwAccelUnavailable(String),

    #[error("GStreamer bus error: {0}")]
    BusError(String),

    #[error("Element not found: {0}")]
    ElementNotFound(String),

    #[error("State change failed: {0}")]
    StateChangeFailed(String),
}

/// Network errors
#[derive(Error, Debug)]
pub enum NetworkError {
    #[error("Request timeout")]
    Timeout,

    #[error("Connection refused")]
    ConnectionRefused,

    #[error("DNS resolution failed: {0}")]
    DnsResolution(String),

    #[error("TLS error: {0}")]
    Tls(String),

    #[error("HTTP error: {status} - {message}")]
    Http { status: u16, message: String },

    #[error("Rate limited: retry after {seconds} seconds")]
    RateLimited { seconds: u64 },

    #[error("Offline")]
    Offline,

    #[error("Invalid URL: {0}")]
    InvalidUrl(String),

    #[error("Request cancelled")]
    Cancelled,

    #[error("Body read error: {0}")]
    BodyRead(String),
}

/// UI errors
#[derive(Error, Debug)]
pub enum UiError {
    #[error("Slint error: {0}")]
    Slint(String),

    #[error("Component not found: {0}")]
    ComponentNotFound(String),

    #[error("Invalid state transition: {0}")]
    InvalidStateTransition(String),

    #[error("Resource not found: {0}")]
    ResourceNotFound(String),

    #[error("Theme error: {0}")]
    Theme(String),
}

/// Secure storage errors
#[derive(Error, Debug)]
pub enum StorageError {
    #[error("Keyring not available: {0}")]
    NotAvailable(String),

    #[error("Entry not found: {0}")]
    NotFound(String),

    #[error("Access denied: {0}")]
    AccessDenied(String),

    #[error("Serialization error: {0}")]
    Serialization(String),

    #[error("Platform error: {0}")]
    Platform(String),
}

impl From<reqwest::Error> for NetworkError {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() {
            NetworkError::Timeout
        } else if err.is_connect() {
            NetworkError::ConnectionRefused
        } else if err.is_request() {
            NetworkError::InvalidUrl(err.to_string())
        } else if let Some(status) = err.status() {
            NetworkError::Http {
                status: status.as_u16(),
                message: err.to_string(),
            }
        } else {
            NetworkError::Http {
                status: 0,
                message: err.to_string(),
            }
        }
    }
}

impl From<keyring::Error> for StorageError {
    fn from(err: keyring::Error) -> Self {
        match err {
            keyring::Error::NoStorageAccess(_) => StorageError::AccessDenied(err.to_string()),
            keyring::Error::NoEntry => {
                StorageError::NotFound("Keyring entry not found".to_string())
            }
            keyring::Error::PlatformFailure(msg) => StorageError::Platform(msg),
            _ => StorageError::Platform(err.to_string()),
        }
    }
}

impl From<gstreamer::Error> for StreamingError {
    fn from(err: gstreamer::Error) -> Self {
        StreamingError::GStreamerInit(err.to_string())
    }
}

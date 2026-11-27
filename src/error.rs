use std::fmt;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug)]
pub enum Error {
    Io(std::io::Error),
    Json(serde_json::Error),
    #[cfg(feature = "rpc")]
    DiscordNotRunning,
    #[cfg(feature = "rpc")]
    Rpc {
        code: i64,
        message: String,
    },
    #[cfg(feature = "http")]
    Http(reqwest::Error),
    #[cfg(feature = "http")]
    Api {
        code: i64,
        message: String,
    },
    #[cfg(feature = "http")]
    SessionExpired,
    #[cfg(feature = "http")]
    UnsupportedRegion,
    #[cfg(feature = "hoyoverse")]
    Crypto(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Io(e) => write!(f, "io: {e}"),
            Error::Json(e) => write!(f, "json: {e}"),
            #[cfg(feature = "rpc")]
            Error::DiscordNotRunning => f.write_str("discord ipc not available"),
            #[cfg(feature = "rpc")]
            Error::Rpc { code, message } => write!(f, "discord rpc error {code}: {message}"),
            #[cfg(feature = "http")]
            Error::Http(e) => write!(f, "http: {e}"),
            #[cfg(feature = "http")]
            Error::Api { code, message } => write!(f, "api error {code}: {message}"),
            #[cfg(feature = "http")]
            Error::SessionExpired => f.write_str("session expired"),
            #[cfg(feature = "http")]
            Error::UnsupportedRegion => f.write_str("not supported in this region"),
            #[cfg(feature = "hoyoverse")]
            Error::Crypto(m) => write!(f, "crypto: {m}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self { Error::Io(e) }
}

impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self { Error::Json(e) }
}

#[cfg(feature = "http")]
impl From<reqwest::Error> for Error {
    fn from(e: reqwest::Error) -> Self { Error::Http(e) }
}

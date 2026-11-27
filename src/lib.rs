pub mod error;
pub mod games;

#[cfg(feature = "rpc")]
pub mod rpc;

#[cfg(feature = "http")]
pub mod discord_link;
#[cfg(feature = "http")]
pub mod session;
#[cfg(feature = "http")]
pub(crate) mod util;

#[cfg(feature = "gryphline")]
pub mod gryphline;
#[cfg(feature = "hoyoverse")]
pub mod hoyoverse;
#[cfg(feature = "kurogames")]
pub mod kurogames;

pub use error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Global,
    China,
}

#[cfg(feature = "http")]
#[derive(Debug, Clone)]
pub enum Captcha {
    GeeTest { lot_number: String, captcha_output: String, pass_token: String, gen_time: String, challenge: String },
    Aigis { aigis: String, verify: String },
}

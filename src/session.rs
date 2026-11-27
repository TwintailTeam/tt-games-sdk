use std::sync::Arc;
use std::time::Duration;

use reqwest::cookie::{CookieStore, Jar};

pub const TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Clone)]
pub struct Http {
    pub client: reqwest::Client,
    pub jar: Arc<Jar>,
}

impl Http {
    pub fn new() -> reqwest::Result<Http> { Http::with_timeout(TIMEOUT) }

    pub fn with_timeout(timeout: Duration) -> reqwest::Result<Http> {
        let jar = Arc::new(Jar::default());
        let client = reqwest::Client::builder().cookie_provider(jar.clone()).timeout(timeout).pool_max_idle_per_host(0).build()?;
        Ok(Http { client, jar })
    }

    pub fn cookies(&self, url: &reqwest::Url) -> Vec<(String, String)> {
        let Some(header) = self.jar.cookies(url).and_then(|v| v.to_str().ok().map(str::to_owned)) else {
            return Vec::new();
        };
        header.split(';').filter_map(|pair| pair.split_once('=')).map(|(name, value)| (name.trim().to_string(), value.trim().to_string())).collect()
    }
}

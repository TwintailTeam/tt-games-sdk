use crate::session::Http;
use crate::{Captcha, Region, Result};

pub struct Session {
    pub http: Http,
    pub region: Region,
    pub account_token: Option<String>,
    pub binding_token: Option<String>,
    pub u8_token: Option<String>,
    pub cred: Option<String>,
    pub uid: String,
    pub role_id: String,
    pub server_id: String,
    pub channel_master_id: i64,
    pub language: String,
    pub captcha: Option<Captcha>,
}

impl Session {
    pub fn new(region: Region) -> Result<Session> { Ok(Session::with_http(Http::new()?, region)) }

    pub fn with_http(http: Http, region: Region) -> Session {
        Session {
            http,
            region,
            account_token: None,
            binding_token: None,
            u8_token: None,
            cred: None,
            uid: String::new(),
            role_id: String::new(),
            server_id: String::new(),
            channel_master_id: 0,
            language: match region {
                Region::China => "zh-cn".to_string(),
                _ => "en-us".to_string(),
            },
            captcha: None,
        }
    }

    pub fn restore(region: Region, account_token: &str) -> Result<Session> {
        let mut session = Session::new(region)?;
        session.account_token = Some(account_token.to_string());
        Ok(session)
    }

    pub fn set_captcha(&mut self, captcha: Captcha) { self.captcha = Some(captcha); }
}

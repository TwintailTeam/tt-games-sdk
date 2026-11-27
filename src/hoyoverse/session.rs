use super::*;
use crate::session::Http;
use crate::{Region, Result};

pub struct Session {
    pub http: Http,
    pub region: Region,
    pub app_id: String,
    pub game_biz: String,
    pub language: String,
    pub device_id: String,
    pub device_fp: String,
    pub passport_base: Option<String>,
    pub mid: String,
    pub aid: String,
    pub stoken: Option<String>,
    pub ltoken: Option<String>,
    pub cookie_token: Option<String>,
    pub event_token: String,
    pub captcha: Option<crate::Captcha>,
}

impl Session {
    pub fn new(region: Region) -> Result<Session> { Ok(Session::with_http(Http::new()?, region)) }

    pub fn with_http(http: Http, region: Region) -> Session {
        Session {
            http,
            region,
            app_id: PLATFORM_APP_ID.to_string(),
            game_biz: PLATFORM_GAME_BIZ.to_string(),
            language: "en-us".to_string(),
            device_id: crate::util::gen_id(),
            device_fp: String::new(),
            passport_base: None,
            mid: String::new(),
            aid: String::new(),
            stoken: None,
            ltoken: None,
            cookie_token: None,
            event_token: String::new(),
            captcha: None,
        }
    }

    pub fn restore(region: Region, aid: &str, mid: &str, stoken: &str) -> Result<Session> {
        let mut session = Session::new(region)?;
        session.aid = aid.to_string();
        session.mid = mid.to_string();
        session.stoken = Some(stoken.to_string());
        Ok(session)
    }

    pub fn restore_cookies(&mut self, cookies: &[(String, String)]) {
        let Ok(url) = reqwest::Url::parse(hosts(self.region).web_login) else {
            return;
        };
        let domain = url.host_str().unwrap_or_default().to_string();
        for (name, value) in cookies {
            self.http.jar.add_cookie_str(&format!("{name}={value}; Domain={domain}; Path=/"), &url);
        }
        apply_cookies(self);
    }

    pub fn cookies(&self) -> Vec<(String, String)> { reqwest::Url::parse(hosts(self.region).web_login).map(|url| self.http.cookies(&url)).unwrap_or_default() }

    pub(crate) fn base(&self) -> &str { self.passport_base.as_deref().unwrap_or(hosts(self.region).passport) }

    pub(crate) fn key(&self) -> &'static str {
        match self.region {
            Region::Global => RSA_PUBKEY_PROD,
            Region::China => RSA_PUBKEY_CN,
        }
    }

    pub fn set_app_id(&mut self, app: AppId) { self.app_id = app.as_str().to_string(); }

    pub fn set_captcha(&mut self, captcha: crate::Captcha) { self.captcha = Some(captcha); }
}

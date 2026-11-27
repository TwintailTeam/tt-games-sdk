use crate::session::Http;
use crate::{Captcha, Region, Result};

pub struct Session {
    pub http: Http,
    pub region: Region,
    pub device_num: String,
    pub language: String,
    pub access_token: String,
    pub token: String,
    pub puid: String,
    pub cuid: String,
    pub user_name: String,
    pub user_id: String,
    pub captcha: Option<Captcha>,
}

impl Session {
    pub fn new(region: Region) -> Result<Session> { Ok(Session::with_http(Http::new()?, region)) }

    pub fn with_http(http: Http, region: Region) -> Session {
        Session {
            http,
            region,
            device_num: crate::util::gen_id().to_uppercase(),
            language: "en".to_string(),
            access_token: String::new(),
            token: String::new(),
            puid: String::new(),
            cuid: String::new(),
            user_name: String::new(),
            user_id: String::new(),
            captcha: None,
        }
    }

    pub fn restore(region: Region, puid: &str, access_token: &str) -> Result<Session> {
        let mut session = Session::new(region)?;
        session.puid = puid.to_string();
        session.access_token = access_token.to_string();
        Ok(session)
    }

    pub fn set_captcha(&mut self, captcha: Captcha) { self.captcha = Some(captcha); }
}

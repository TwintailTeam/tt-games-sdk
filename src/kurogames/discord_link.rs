use super::*;
use crate::discord_link::{DiscordLink as LinkApi, LinkStatus, OAuthStep};
use crate::session::Http;
use crate::{Error, Region, Result};

pub struct AkiLink {
    pub http: Http,
    pub region: Region,
    pub puid: String,
    pub cuid: String,
    pub user_name: String,
    pub user_id: String,
    pub access_token: String,
    pub token: String,
    pub server_time: i64,
    pub language: String,
    pub discord_client_id: String,
    pub discord_scope: String,
}

impl AkiLink {
    pub async fn new(session: &Session) -> Result<AkiLink> {
        if session.region != Region::Global {
            return Err(Error::UnsupportedRegion);
        }
        let mut link = AkiLink::with_http(session.http.clone(), session.region);
        link.puid = session.puid.clone();
        link.cuid = session.cuid.clone();
        link.user_name = session.user_name.clone();
        link.user_id = session.user_id.clone();
        link.access_token = session.access_token.clone();
        link.language = session.language.clone();
        link.server_time = parse_timestamp_ms(&link.config().await?.data.timestamp);
        Ok(link)
    }

    pub fn with_http(http: Http, region: Region) -> AkiLink {
        AkiLink {
            http,
            region,
            puid: String::new(),
            cuid: String::new(),
            user_name: String::new(),
            user_id: String::new(),
            access_token: String::new(),
            token: String::new(),
            server_time: 0,
            language: "en".to_string(),
            discord_client_id: String::new(),
            discord_scope: String::new(),
        }
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let mut builder = self
            .http
            .client
            .request(method, format!("{API}{path}"))
            .header("timestamp", self.server_time.to_string())
            .header("signature", link_signature(self.server_time));
        if !self.token.is_empty() && path != GET_USER_DATA && path != GET_DISCORD_DATA {
            builder = builder.header("token", &self.token);
        }
        builder
    }

    pub async fn config(&self) -> Result<ConfigRsp> { Ok(self.request(reqwest::Method::GET, CONFIG).send().await?.json().await?) }

    pub async fn get_user_data(&mut self) -> Result<UserDataRsp> {
        let body = GetUserDataReq { puid: &self.puid, c_uid: &self.cuid, c_name: &self.user_name, access_token: &self.access_token };
        let rsp: UserDataRsp = self.request(reqwest::Method::POST, GET_USER_DATA).json(&body).send().await?.json().await?;
        if rsp.code == retcode::LINK_OK && !rsp.data.token.is_empty() {
            self.token = rsp.data.token.clone();
        }
        Ok(rsp)
    }

    pub async fn get_server_user_data(&self, server: AkiServer) -> Result<ServerUserDataRsp> {
        let body = GetServerUserDataReq { server: server.linking_id(), puid: &self.puid, c_uid: &self.cuid };
        Ok(self.request(reqwest::Method::POST, GET_SERVER_USER_DATA).json(&body).send().await?.json().await?)
    }

    pub async fn bind_game_role(&self, server: AkiServer, role: &ServerRole) -> Result<LinkStatusRsp> {
        let body = BindGameRoleReq {
            puid: &self.puid,
            game_user_id: &self.user_id,
            game_username: &self.user_name,
            game_user_account: &self.access_token,
            game_role_id: &role.game_role_id,
            game_role_username: &role.game_role_username,
            game_role_level: &role.game_role_level,
            server: server.linking_id(),
            c_uid: &self.cuid,
        };
        Ok(self.request(reqwest::Method::POST, BIND_GAME_ROLE).json(&body).send().await?.json().await?)
    }

    pub async fn get_discord_data(&self, code: &str) -> Result<DiscordDataRsp> {
        let body = GetDiscordDataReq { code, redirect_url: DISCORD_REDIRECT_URI };
        Ok(self.request(reqwest::Method::POST, GET_DISCORD_DATA).json(&body).send().await?.json().await?)
    }

    pub async fn bind(&self, discord: &DiscordInfo) -> Result<LinkStatusRsp> {
        let body = BindReq {
            discord_user_id: &discord.discord_user_id,
            discord_username: &discord.discord_username,
            discord_avatar: &discord.discord_avatar,
            discord_id: &discord.discord_id,
            puid: &self.puid,
        };
        Ok(self.request(reqwest::Method::POST, BIND).json(&body).send().await?.json().await?)
    }

    pub async fn untie(&self, discord_user_id: &str) -> Result<LinkStatusRsp> {
        let body = UntieReq { discord_user_id, puid: &self.puid };
        Ok(self.request(reqwest::Method::POST, UNTIE).json(&body).send().await?.json().await?)
    }
}

impl LinkApi for AkiLink {
    async fn status(&mut self) -> Result<LinkStatus> {
        let info = self.get_user_data().await?.data;
        Ok(LinkStatus {
            linked: !info.discord_user_id.is_empty(),
            discord_user_id: (!info.discord_user_id.is_empty()).then(|| info.discord_user_id.clone()),
            discord_name: (!info.discord_username.is_empty()).then(|| info.discord_username.clone()),
            ..LinkStatus::default()
        })
    }

    async fn begin_oauth(&mut self) -> Result<OAuthStep> {
        Ok(OAuthStep {
            url: format!(
                "{DISCORD_AUTHORIZE}?client_id={}&redirect_uri={}&response_type=code&scope={}",
                self.discord_client_id,
                crate::util::pct(DISCORD_REDIRECT_URI),
                crate::util::pct(&self.discord_scope)
            ),
            redirect_prefix: DISCORD_REDIRECT_URI.to_string(),
        })
    }

    async fn finish_oauth(&mut self, redirect: Option<&str>) -> Result<()> {
        let Some(code) = redirect.and_then(|r| r.split("code=").nth(1)).map(|s| s.split('&').next().unwrap_or_default().to_string()) else {
            return Ok(());
        };
        if code.is_empty() {
            return Ok(());
        }
        let discord = self.get_discord_data(&code).await?.data;
        let bound = self.bind(&discord).await?;
        if bound.code != retcode::LINK_OK {
            return Err(Error::Api { code: bound.code, message: bound.message });
        }
        Ok(())
    }

    async fn claim_reward(&mut self) -> Result<()> { Err(Error::UnsupportedRegion) }

    async fn unlink(&mut self) -> Result<()> {
        let info = self.get_user_data().await?.data;
        self.untie(&info.discord_user_id).await?;
        Ok(())
    }
}

pub struct HaruLink {
    pub http: Http,
    pub region: Region,
    pub server: HaruServer,
    pub puid: String,
    pub cuid: String,
    pub user_name: String,
    pub user_id: String,
    pub access_token: String,
    pub info_token: String,
    pub cid: String,
    pub language: String,
    pub discord_client_id: String,
    pub discord_scope: String,
}

impl HaruLink {
    pub async fn new(session: &Session, server: HaruServer) -> Result<HaruLink> {
        if session.region != Region::Global {
            return Err(Error::UnsupportedRegion);
        }
        let mut link = HaruLink::with_http(session.http.clone(), session.region, server);
        link.puid = session.puid.clone();
        link.cuid = session.cuid.clone();
        link.user_name = session.user_name.clone();
        link.user_id = session.user_id.clone();
        link.access_token = session.access_token.clone();
        link.language = session.language.clone();
        link.config().await?;
        link.login().await?;
        Ok(link)
    }

    pub fn with_http(http: Http, region: Region, server: HaruServer) -> HaruLink {
        HaruLink {
            http,
            region,
            server,
            puid: String::new(),
            cuid: String::new(),
            user_name: String::new(),
            user_id: String::new(),
            access_token: String::new(),
            info_token: String::new(),
            cid: String::new(),
            language: "en".to_string(),
            discord_client_id: String::new(),
            discord_scope: String::new(),
        }
    }

    fn request(&self, path: &str) -> reqwest::RequestBuilder {
        let mut builder = self.http.client.post(format!("{PGR_API}{path}")).header("X-BLM-FRID", crate::util::gen_id());
        if !self.info_token.is_empty() {
            builder = builder.header("Authorization", format!("Bearer {}", self.info_token));
        }
        if !self.cid.is_empty() {
            builder = builder.header("X-BLM-CID", &self.cid);
        }
        builder
    }

    pub async fn config(&mut self) -> Result<PgrConfigRsp> {
        let resp = self.request(PGR_CONFIG).json(&serde_json::json!({})).send().await?;
        if self.cid.is_empty() {
            if let Some(value) = resp.headers().get("x-request-id").and_then(|value| value.to_str().ok()) {
                self.cid = value.to_string();
            }
        }
        Ok(resp.json().await?)
    }

    pub async fn login(&mut self) -> Result<PgrLoginRsp> {
        let body = PgrLoginReq {
            cuid: &self.cuid,
            puid: &self.puid,
            user_id: &self.user_id,
            cname: &self.user_name,
            access_token: &self.access_token,
            server: self.server.server_id(),
            source: PGR_LOGIN_SOURCE,
        };
        let rsp: PgrLoginRsp = self.request(PGR_LOGIN).json(&body).send().await?.json().await?;
        if rsp.code == retcode::LINK_OK && !rsp.data.is_empty() {
            self.info_token = rsp.data.clone();
        }
        Ok(rsp)
    }

    pub async fn user_info(&self) -> Result<PgrUserInfoRsp> { Ok(self.request(PGR_USER_INFO).json(&serde_json::json!({})).send().await?.json().await?) }

    pub async fn get_discord_data(&self, code: &str) -> Result<PgrDiscordDataRsp> {
        let body = PgrDiscordDataReq { code, app_id: &self.discord_client_id, is_text: false };
        Ok(self.request(PGR_DISCORD_DATA).json(&body).send().await?.json().await?)
    }

    pub async fn bind(&self, discord: &PgrDiscordInfo) -> Result<PgrLinkStatusRsp> {
        let body = PgrBindReq {
            discord_user_id: &discord.discord_user_id,
            discord_username: &discord.discord_username,
            discord_avatar: &discord.discord_avatar,
            puid: &self.puid,
        };
        Ok(self.request(PGR_BIND).json(&body).send().await?.json().await?)
    }

    pub async fn untie(&self, discord_user_id: &str) -> Result<PgrLinkStatusRsp> {
        let body = PgrUntieReq { discord_user_id, puid: &self.puid };
        Ok(self.request(PGR_UNTIE).json(&body).send().await?.json().await?)
    }
}

impl LinkApi for HaruLink {
    async fn status(&mut self) -> Result<LinkStatus> {
        let info = self.user_info().await?.data;
        Ok(LinkStatus {
            linked: !info.discord_user_id.is_empty(),
            discord_user_id: (!info.discord_user_id.is_empty()).then(|| info.discord_user_id.clone()),
            discord_name: (!info.discord_username.is_empty()).then(|| info.discord_username.clone()),
            ..LinkStatus::default()
        })
    }

    async fn begin_oauth(&mut self) -> Result<OAuthStep> {
        Ok(OAuthStep {
            url: format!(
                "{DISCORD_AUTHORIZE}?client_id={}&redirect_uri={}&response_type=code&scope={}",
                self.discord_client_id,
                crate::util::pct(PGR_REDIRECT_URI),
                crate::util::pct(&self.discord_scope)
            ),
            redirect_prefix: PGR_REDIRECT_URI.to_string(),
        })
    }

    async fn finish_oauth(&mut self, redirect: Option<&str>) -> Result<()> {
        let Some(code) = redirect.and_then(|r| r.split("code=").nth(1)).map(|s| s.split('&').next().unwrap_or_default().to_string()) else {
            return Ok(());
        };
        if code.is_empty() {
            return Ok(());
        }
        let discord = self.get_discord_data(&code).await?.data;
        let bound = self.bind(&discord).await?;
        if bound.code != retcode::LINK_OK {
            return Err(Error::Api { code: bound.code, message: bound.message });
        }
        Ok(())
    }

    async fn claim_reward(&mut self) -> Result<()> { Err(Error::UnsupportedRegion) }

    async fn unlink(&mut self) -> Result<()> {
        let info = self.user_info().await?.data;
        self.untie(&info.discord_user_id).await?;
        Ok(())
    }
}

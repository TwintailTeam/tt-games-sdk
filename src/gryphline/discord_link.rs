use super::*;
use crate::discord_link::{DiscordLink as LinkApi, LinkStatus, OAuthStep};
use crate::games::Game;
use crate::session::Http;
use crate::{Error, Region, Result};

pub struct DiscordLink {
    pub http: Http,
    pub region: Region,
    pub game: Game,
    pub account_token: String,
    pub u8_token: String,
    pub server_id: String,
}

impl DiscordLink {
    pub fn new(session: &Session, game: Game) -> Result<DiscordLink> {
        app_code(game).ok_or(Error::UnsupportedRegion)?;
        let account_token = session.account_token.clone().ok_or(Error::SessionExpired)?;
        let u8_token = session.u8_token.clone().ok_or(Error::SessionExpired)?;
        Ok(DiscordLink::with_http(session.http.clone(), session.region, game, account_token, u8_token, session.server_id.clone()))
    }

    pub fn with_http(http: Http, region: Region, game: Game, account_token: String, u8_token: String, server_id: String) -> DiscordLink {
        DiscordLink { http, region, game, account_token, u8_token, server_id }
    }

    fn act(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let url = format!("{}{}", hosts(self.region).act, path);
        self.http
            .client
            .request(method, url)
            .header("x-account-token", &self.account_token)
            .header("x-role-token", &self.u8_token)
            .header("x-role-server-id", &self.server_id)
    }

    fn common(&self) -> ActCommon<'_> { ActCommon { app_code: app_code(self.game).unwrap_or_default(), channel: CHANNEL } }

    pub async fn login(&self) -> Result<BindingInfoRsp> {
        let body = ActLoginReq { app_code: app_code(self.game).unwrap_or_default(), channel: CHANNEL, u8_token: &self.u8_token, server_id: &self.server_id };
        Ok(self.act(reqwest::Method::POST, act::LOGIN).json(&body).send().await?.json().await?)
    }

    pub async fn binding_info(&self) -> Result<BindingInfoRsp> {
        let query = crate::util::query(&[("appCode", app_code(self.game).unwrap_or_default()), ("channel", CHANNEL)]);
        Ok(self.act(reqwest::Method::GET, &format!("{}{}", act::BINDING_INFO, query)).send().await?.json().await?)
    }

    pub async fn oauth_authorize(&self) -> Result<AuthorizeRsp> {
        Ok(self.act(reqwest::Method::POST, act::OAUTH_AUTHORIZE).json(&self.common()).send().await?.json().await?)
    }

    pub async fn cancel_pending_oauth(&self) -> Result<ActStatusRsp> {
        Ok(self.act(reqwest::Method::POST, act::OAUTH_CANCEL).json(&self.common()).send().await?.json().await?)
    }

    pub async fn bind(&self, open_id: &str) -> Result<ActStatusRsp> {
        let body = ActBindReq { app_code: app_code(self.game).unwrap_or_default(), channel: CHANNEL, open_id };
        Ok(self.act(reqwest::Method::POST, act::BIND).json(&body).send().await?.json().await?)
    }

    pub async fn unbind(&self) -> Result<ActStatusRsp> { Ok(self.act(reqwest::Method::POST, act::UNBIND).json(&self.common()).send().await?.json().await?) }

    pub async fn reward_claim(&self) -> Result<ActStatusRsp> {
        Ok(self.act(reqwest::Method::POST, act::REWARD_CLAIM).json(&self.common()).send().await?.json().await?)
    }

    pub async fn theme(&self, theme_id: &str) -> Result<ActStatusRsp> {
        let body = ActThemeReq { app_code: app_code(self.game).unwrap_or_default(), channel: CHANNEL, theme_id };
        Ok(self.act(reqwest::Method::POST, act::THEME).json(&body).send().await?.json().await?)
    }

    pub async fn logout(&self) -> Result<ActStatusRsp> { Ok(self.act(reqwest::Method::POST, act::LOGOUT).send().await?.json().await?) }
}

impl LinkApi for DiscordLink {
    async fn status(&mut self) -> Result<LinkStatus> {
        let info = self.binding_info().await?.data;
        Ok(LinkStatus {
            linked: info.channel_info.is_some(),
            discord_user_id: info.channel_info.as_ref().map(|c| c.open_id.clone()),
            discord_name: info.channel_info.as_ref().filter(|c| !c.channel_user_name.is_empty()).map(|c| c.channel_user_name.clone()),
            reward_claimable: info.claim_reward_at.map(|t| t > 0),
            oauth_pending: info.pending_o_auth.is_some(),
            pending_discord_id: info.pending_o_auth.as_ref().map(|p| p.open_id.clone()),
            unlink_allowed: info.auth_level.map(|l| l > 0),
        })
    }

    async fn begin_oauth(&mut self) -> Result<OAuthStep> {
        let url = self.oauth_authorize().await?.data.auth_url;
        Ok(OAuthStep { url, redirect_prefix: String::new() })
    }

    async fn finish_oauth(&mut self, redirect: Option<&str>) -> Result<()> {
        let _ = redirect;
        let Some(pending) = self.binding_info().await?.data.pending_o_auth else {
            return Ok(());
        };
        let bound = self.bind(&pending.open_id).await?;
        if bound.code != 0 {
            return Err(Error::Api { code: bound.code, message: bound.msg });
        }
        Ok(())
    }

    async fn claim_reward(&mut self) -> Result<()> {
        self.reward_claim().await?;
        Ok(())
    }

    async fn unlink(&mut self) -> Result<()> {
        self.unbind().await?;
        Ok(())
    }
}

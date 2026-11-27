use super::*;
use crate::discord_link::{DiscordLink as LinkApi, LinkStatus, OAuthStep};
use crate::games::Game;
use crate::session::Http;
use crate::{Error, Region, Result};

pub struct DiscordLink {
    pub http: Http,
    pub game: Game,
    pub role: Role,
    pub lang: String,
    pub cookie: String,
    pub discord_scope: String,
    config: LinkConfig,
}

impl DiscordLink {
    pub fn new(session: &Session, game: Game, role: Role) -> Result<DiscordLink> {
        if session.region != Region::Global {
            return Err(Error::UnsupportedRegion);
        }
        let mut link = DiscordLink::with_http(session.http.clone(), game, role)?;
        link.cookie = account_cookie(session);
        link.lang = session.language.clone();
        Ok(link)
    }

    pub fn with_http(http: Http, game: Game, role: Role) -> Result<DiscordLink> {
        let config = link_config(game).ok_or(Error::UnsupportedRegion)?;
        Ok(DiscordLink { http, game, role, lang: "en-us".to_string(), cookie: String::new(), discord_scope: String::new(), config })
    }

    fn url(&self, path: &str) -> String {
        let sep = if path.contains('?') { '&' } else { '?' };
        let pairs = [
            ("game_biz", self.config.game_biz),
            ("lang", self.lang.as_str()),
            ("badge_uid", self.role.game_uid.as_str()),
            ("badge_region", self.role.region.as_str()),
            ("uid", self.role.game_uid.as_str()),
            ("region", self.role.region.as_str()),
        ];
        let mut q = String::new();
        for (k, v) in pairs {
            if v.is_empty() {
                continue;
            }
            q.push(if q.is_empty() { sep } else { '&' });
            q.push_str(k);
            q.push('=');
            q.push_str(&crate::util::pct(v));
        }
        format!("{}{}{}", self.config.host, path, q)
    }

    fn nap_url(&self, path: &str) -> String {
        let query =
            crate::util::query(&[("badge_uid", self.role.game_uid.as_str()), ("badge_region", self.role.region.as_str()), ("source", NAP_REWARD_SOURCE_WEB)]);
        format!("{NAP_REWARD_BASE}{path}{query}")
    }

    fn act_headers(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        req.header("Cookie", &self.cookie).header("Origin", ACT_ORIGIN).header("Referer", ACT_REFERER)
    }

    pub async fn index_v2(&self) -> Result<IndexV2Rsp> {
        let resp = self.act_headers(self.http.client.get(self.url(self.config.index))).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_login_info(&self) -> Result<GetLoginInfoRsp> {
        let resp = self.act_headers(self.http.client.get(self.url(self.config.login_info))).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn bind_v2(&self) -> Result<BindResultRsp> {
        let req = self.act_headers(self.http.client.post(self.url(self.config.bind))).json(&serde_json::json!({}));
        Ok(req.send().await?.json().await?)
    }

    pub async fn unbind_v2(&self) -> Result<BindResultRsp> {
        let body = UnbindV2Req { region: &self.role.region, uid: &self.role.game_uid };
        let req = self.act_headers(self.http.client.post(self.url(self.config.unbind))).json(&body);
        Ok(req.send().await?.json().await?)
    }

    pub async fn reward_index(&self) -> Result<RewardIndexRsp> {
        let resp = self.act_headers(self.http.client.get(self.url(self.config.reward_index))).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn award(&self) -> Result<AwardRsp> {
        let body = AwardReq { reward_id: REWARD_ID, game_biz: self.config.game_biz };
        let req = self.act_headers(self.http.client.post(self.url(self.config.reward_award))).json(&body);
        Ok(req.send().await?.json().await?)
    }

    pub async fn doorman_logout(&self) -> Result<DoormanLogoutRsp> {
        let resp = self.act_headers(self.http.client.get(self.url(self.config.logout))).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn nap_reward_index(&self) -> Result<NapRewardIndexRsp> {
        let resp = self.act_headers(self.http.client.get(self.nap_url(NAP_REWARD_INDEX))).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn nap_receive_reward(&self) -> Result<NapReceiveRewardRsp> {
        let req = self.act_headers(self.http.client.post(self.nap_url(NAP_REWARD_RECEIVE))).json(&serde_json::json!({}));
        Ok(req.send().await?.json().await?)
    }
}

impl LinkApi for DiscordLink {
    async fn status(&mut self) -> Result<LinkStatus> {
        if self.game == Game::Nap {
            let status = self.nap_reward_index().await?.data.status;
            return Ok(LinkStatus {
                linked: matches!(status, NapRewardStatus::StatusCanReceive | NapRewardStatus::StatusReceived),
                reward_claimable: match status {
                    NapRewardStatus::StatusCanReceive => Some(true),
                    NapRewardStatus::StatusReceived => Some(false),
                    _ => None,
                },
                ..LinkStatus::default()
            });
        }
        let index = self.index_v2().await?.data;
        let mut status = LinkStatus { linked: index.linked(), ..LinkStatus::default() };
        if index.linked() {
            let info = index.third_party_user_info;
            status.discord_user_id = Some(info.open_id);
            status.discord_name = Some(info.display_name);
            status.reward_claimable =
                self.reward_index().await.ok().map(|r| r.data.reward_list.iter().any(|e| e.reward_id == REWARD_ID && e.status == REWARD_DONE));
        } else if let Ok(info) = self.get_login_info().await {
            status.oauth_pending = !info.data.ext.display_name.is_empty();
        }
        Ok(status)
    }

    async fn begin_oauth(&mut self) -> Result<OAuthStep> {
        if self.game == Game::Nap {
            return Err(Error::UnsupportedRegion);
        }
        Ok(OAuthStep {
            url: format!("{}{}?scope={}", self.config.host, self.config.oauth, self.discord_scope),
            redirect_prefix: format!("{}{}", self.config.host, self.config.exchange),
        })
    }

    async fn finish_oauth(&mut self, redirect: Option<&str>) -> Result<()> {
        let _ = redirect;
        let bound = self.bind_v2().await?;
        if !bound.data.is_succ {
            return Err(Error::Api { code: bound.retcode, message: bound.message });
        }
        Ok(())
    }

    async fn claim_reward(&mut self) -> Result<()> {
        if self.game == Game::Nap {
            self.nap_receive_reward().await?;
            return Ok(());
        }
        self.award().await?;
        Ok(())
    }

    async fn unlink(&mut self) -> Result<()> {
        if self.game == Game::Nap {
            return Err(Error::UnsupportedRegion);
        }
        self.unbind_v2().await?;
        let _ = self.doorman_logout().await;
        Ok(())
    }
}

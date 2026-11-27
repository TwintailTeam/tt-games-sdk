use super::*;
use crate::Result;

impl Session {
    pub async fn badge_login_account(&mut self, game_biz: &str, region: &str, uid: &str) -> Result<BadgeRoleRsp> {
        let body = BadgeLoginAccountReq { game_biz, lang: &self.language, region, uid };
        let url = format!("{BADGE_BASE}{BADGE_LOGIN_ACCOUNT}");
        let resp = self.http.client.post(url).header("Cookie", account_cookie(self)).json(&body).send().await?;
        self.take_event_token(&resp);
        Ok(resp.json().await?)
    }

    pub async fn badge_login_authkey(&mut self, game_biz: &str, authkey: &AuthKey, age_gate_biz: &str) -> Result<BadgeRoleRsp> {
        let key = authkey.decoded();
        let ver = authkey.authkey_ver.to_string();
        let sign = authkey.sign_type.to_string();
        let query = crate::util::query(&[
            ("authkey", key.as_str()),
            ("authkey_ver", ver.as_str()),
            ("sign_type", sign.as_str()),
            ("lang", self.language.as_str()),
            ("game_biz", game_biz),
            ("age_gate_biz", age_gate_biz),
        ]);
        let resp = self.http.client.get(format!("{BADGE_BASE}{BADGE_LOGIN_AUTHKEY}{query}")).send().await?;
        self.take_event_token(&resp);
        Ok(resp.json().await?)
    }

    pub async fn badge_login_info(&self, game_biz: &str) -> Result<BadgeRoleRsp> {
        let query = crate::util::query(&[("game_biz", game_biz), ("lang", self.language.as_str())]);
        let url = format!("{BADGE_BASE}{BADGE_LOGIN_INFO}{query}");
        Ok(self.http.client.get(url).header("Cookie", account_cookie(self)).send().await?.json().await?)
    }

    pub async fn badge_logout(&self, game_biz: &str) -> Result<BadgeLogoutRsp> {
        let body = BadgeLogoutReq { game_biz, lang: &self.language };
        let url = format!("{BADGE_BASE}{BADGE_LOGOUT}");
        Ok(self.http.client.post(url).header("Cookie", account_cookie(self)).json(&body).send().await?.json().await?)
    }

    pub async fn badge_region_list(&self, game_biz: &str) -> Result<BadgeRegionListRsp> {
        let query = crate::util::query(&[("game_biz", game_biz), ("lang", self.language.as_str())]);
        Ok(self.http.client.get(format!("{BADGE_BASE}{BADGE_REGION_LIST}{query}")).send().await?.json().await?)
    }

    fn take_event_token(&mut self, resp: &reqwest::Response) {
        let minted: Vec<String> = resp.cookies().filter(|c| c.name().starts_with(EVENT_TOKEN_PREFIX)).map(|c| format!("{}={}", c.name(), c.value())).collect();
        if !minted.is_empty() {
            self.event_token = minted.join(";");
        }
    }
}

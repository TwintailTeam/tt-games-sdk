use super::*;
use crate::{Error, Region, Result};

impl Session {
    pub async fn get_stoken_by_game_token(&mut self, account_id: i64, game_token: &str) -> Result<LoginRsp> {
        let captcha = self.captcha.take();
        let body = GetSTokenByGameTokenReq { account_id, game_token };
        let url = format!("{}{}", hosts(self.region).cookie, cookie::STOKEN_BY_GAME_TOKEN);
        let resp = rpc(self, self.http.client.post(url), captcha.as_ref()).json(&body).send().await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: LoginRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        apply_login(self, &rsp.data);
        Ok(rsp)
    }

    pub async fn get_token_by_game_token(&mut self, game_token: &str) -> Result<LoginRsp> {
        if self.region != Region::China {
            return Err(Error::UnsupportedRegion);
        }
        let captcha = self.captcha.take();
        let raw = serde_json::to_string(&GetTokenByGameTokenReq { game_token })?;
        let url = format!("{}{}", self.base(), cn_session::TOKEN_BY_GAME_TOKEN);
        let resp = rpc(self, self.http.client.post(url), captcha.as_ref())
            .header("ds", ds(self.region, &raw, ""))
            .header("content-type", "application/json")
            .body(raw)
            .send()
            .await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: LoginRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        apply_login(self, &rsp.data);
        Ok(rsp)
    }

    pub async fn get_token_by_stoken(&self) -> Result<LoginRsp> {
        if self.region != Region::China {
            return Err(Error::UnsupportedRegion);
        }
        let raw = serde_json::to_string(&GetTokenBySTokenReq { mid: &self.mid, stoken: self.stoken.as_deref().ok_or(Error::SessionExpired)? })?;
        let url = format!("{}{}", self.base(), cn_session::TOKEN_BY_STOKEN);
        let resp = rpc(self, self.http.client.post(url), None)
            .header("ds", ds(self.region, &raw, ""))
            .header("content-type", "application/json")
            .body(raw)
            .send()
            .await?;
        Ok(resp.json().await?)
    }

    pub async fn verify_stoken(&self) -> Result<TokenVerificationRsp> {
        let body = VerifySTokenReq { mid: &self.mid, stoken: self.stoken.as_deref().ok_or(Error::SessionExpired)? };
        let url = format!("{}{}", self.base(), VERIFY_STOKEN);
        let resp = rpc(self, self.http.client.post(url), None).json(&body).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn verify_ltoken(&self, ltoken: &str) -> Result<TokenVerificationRsp> {
        let url = format!("{}{}", self.base(), VERIFY_LTOKEN);
        let req = rpc(self, self.http.client.post(url), None).header("Cookie", ltoken_cookie(&self.aid, &self.mid, ltoken)).json(&serde_json::json!({}));
        Ok(req.send().await?.json().await?)
    }

    pub async fn verify_cookie_token(&self, cookie_token: &str) -> Result<TokenVerificationRsp> {
        let url = format!("{}{}", self.base(), VERIFY_COOKIE_TOKEN);
        let req =
            rpc(self, self.http.client.post(url), None).header("Cookie", cookie_token_cookie(&self.aid, &self.mid, cookie_token)).json(&serde_json::json!({}));
        Ok(req.send().await?.json().await?)
    }

    pub async fn get_by_stoken(&self) -> Result<TokenVerificationRsp> {
        let body = GetTokenBySTokenReq { mid: &self.mid, stoken: self.stoken.as_deref().ok_or(Error::SessionExpired)? };
        let url = format!("{}{}", self.base(), GET_BY_STOKEN);
        let resp = rpc(self, self.http.client.post(url), None).json(&body).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_cross_token_url_by_stoken(&self, dest: &str) -> Result<GetCrossTokenUrlBySTokenRsp> {
        let body = GetCrossTokenUrlBySTokenReq { mid: &self.mid, stoken: self.stoken.as_deref().ok_or(Error::SessionExpired)?, dest };
        let url = format!("{}{}", self.base(), CROSS_TOKEN_URL_BY_STOKEN);
        let resp = rpc(self, self.http.client.post(url), None).json(&body).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn create_auth_ticket_by_stoken(&self, game_biz: &str) -> Result<CreateAuthTicketBySTokenRsp> {
        let body = CreateAuthTicketBySTokenReq { mid: &self.mid, stoken: self.stoken.as_deref().ok_or(Error::SessionExpired)?, biz_name: game_biz };
        let url = format!("{}{}", self.base(), CREATE_AUTH_TICKET_BY_STOKEN);
        let resp = rpc(self, self.http.client.post(url), None).json(&body).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_ltoken_by_stoken(&self) -> Result<GetLTokenBySTokenRsp> {
        let st = self.stoken.as_deref().ok_or(Error::SessionExpired)?;
        let body = GetTokenBySTokenReq { mid: &self.mid, stoken: st };
        let url = format!("{}{}", hosts(self.region).cookie, cookie::LTOKEN_BY_STOKEN);
        let resp = self.http.client.post(url).header("Cookie", stoken_cookie(&self.mid, st)).json(&body).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_cookie_account_info_by_stoken(&self) -> Result<CookieAccountInfoRsp> {
        let st = self.stoken.as_deref().ok_or(Error::SessionExpired)?;
        let body = GetTokenBySTokenReq { mid: &self.mid, stoken: st };
        let url = format!("{}{}", hosts(self.region).cookie, cookie::COOKIE_ACCOUNT_INFO_BY_STOKEN);
        let resp = self.http.client.post(url).header("Cookie", stoken_cookie(&self.mid, st)).json(&body).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_action_ticket_by_stoken(&self, action_type: ActionType) -> Result<GetActionTicketBySTokenRsp> {
        let st = self.stoken.as_deref().ok_or(Error::SessionExpired)?;
        let body = GetActionTicketBySTokenReq { mid: &self.mid, stoken: st, action_type: action_type.as_str() };
        let url = format!("{}{}", hosts(self.region).cookie, cookie::ACTION_TICKET_BY_STOKEN);
        let resp = self.http.client.post(url).header("Cookie", stoken_cookie(&self.mid, st)).json(&body).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_cookie_account_info_by_game_token(&self, game_token: &str) -> Result<CookieAccountInfoRsp> {
        let q = crate::util::query(&[("game_token", game_token)]);
        let url = format!("{}{}{}", hosts(self.region).cookie, cookie::COOKIE_ACCOUNT_INFO_BY_GAME_TOKEN, q);
        let resp = self.http.client.get(url).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_multi_token_by_login_ticket(&self, uid: &str, login_ticket: &str) -> Result<GetMultiTokenByLoginTicketRsp> {
        let q = crate::util::query(&[("login_ticket", login_ticket), ("token_types", "3"), ("uid", uid)]);
        let url = format!("{}{}{}", hosts(self.region).cookie, cookie::MULTI_TOKEN_BY_LOGIN_TICKET, q);
        let resp = self.http.client.get(url).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_user_account_info_by_cookie_token(&self, cookie_token: &str) -> Result<AccountProfileRsp> {
        let url = format!("{}{}", hosts(self.region).cookie, cookie::USER_ACCOUNT_INFO_BY_COOKIE_TOKEN);
        let resp = self.http.client.get(url).header("Cookie", cookie_token_cookie(&self.aid, &self.mid, cookie_token)).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_user_account_info_by_ltoken(&self, ltoken: &str) -> Result<AccountProfileRsp> {
        let url = format!("{}{}", hosts(self.region).cookie, cookie::USER_ACCOUNT_INFO_BY_LTOKEN);
        let resp = self.http.client.get(url).header("Cookie", ltoken_cookie(&self.aid, &self.mid, ltoken)).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_user_game_roles_by_ltoken(&self, game_biz: &str, ltoken: &str) -> Result<GameRolesRsp> {
        let url = format!("{}{}{}", hosts(self.region).roles, binding::USER_GAME_ROLES_BY_LTOKEN, crate::util::query(&[("game_biz", game_biz)]));
        let resp = self.http.client.get(url).header("Cookie", ltoken_cookie(&self.aid, &self.mid, ltoken)).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_user_game_roles_by_cookie_token(&self, game_biz: &str, cookie_token: &str) -> Result<GameRolesRsp> {
        let url = format!("{}{}{}", hosts(self.region).roles, binding::USER_GAME_ROLES_BY_COOKIE_TOKEN, crate::util::query(&[("game_biz", game_biz)]));
        let resp = self.http.client.get(url).header("Cookie", cookie_token_cookie(&self.aid, &self.mid, cookie_token)).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn get_all_regions(&self, game_biz: &str) -> Result<AllRegionsRsp> {
        let url = format!("{}{}{}", hosts(self.region).game_account, binding::ALL_REGIONS, crate::util::query(&[("game_biz", game_biz)]));
        Ok(self.http.client.get(url).send().await?.json().await?)
    }

    pub async fn get_user_game_roles_of_region_by_cookie_token(&self, game_biz: &str, cookie_token: &str) -> Result<GameRolesRsp> {
        let url = format!(
            "{}{}{}",
            hosts(self.region).game_account,
            cookie::USER_GAME_ROLES_OF_REGION_BY_COOKIE_TOKEN,
            crate::util::query(&[("game_biz", game_biz)])
        );
        let resp = self.http.client.get(url).header("Cookie", cookie_token_cookie(&self.aid, &self.mid, cookie_token)).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn gen_auth_key(&self, game_biz: &str, game_uid: &str, server: &str, auth_appid: AuthAppId) -> Result<AuthKeyRsp> {
        let st = self.stoken.as_deref().ok_or(Error::SessionExpired)?;
        let raw = serde_json::to_string(&GenAuthKeyReq { game_uid, region: server, game_biz, auth_appid: auth_appid.as_str() })?;
        let url = format!("{}{}", hosts(self.region).cookie, cookie::GEN_AUTH_KEY);
        let resp = self
            .http
            .client
            .post(url)
            .header("content-type", "application/json")
            .header("Cookie", stoken_cookie(&self.mid, st))
            .header("ds", ds(self.region, &raw, ""))
            .body(raw)
            .send()
            .await?;
        Ok(resp.json().await?)
    }

    pub async fn gen_auth_key_by_cookie_token(&self, game_biz: &str, game_uid: &str, server: &str, auth_appid: AuthAppId) -> Result<AuthKeyRsp> {
        let cookie_token = self.cookie_token.as_deref().ok_or(Error::SessionExpired)?;
        let raw = serde_json::to_string(&GenAuthKeyReq { game_uid, region: server, game_biz, auth_appid: auth_appid.as_str() })?;
        let url = format!("{}{}", hosts(self.region).authkey, cookie::GEN_AUTHKEY_BY_COOKIE_TOKEN);
        let mut req = self
            .http
            .client
            .post(url)
            .header("content-type", "application/json")
            .header("Cookie", cookie_token_cookie(&self.aid, &self.mid, cookie_token))
            .body(raw.clone());
        if self.region == Region::China {
            req = req.header("ds", ds(self.region, &raw, ""));
        }
        Ok(req.send().await?.json().await?)
    }
}

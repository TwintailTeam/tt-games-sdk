use super::*;
use crate::games::Game;
use crate::{Error, Result};

impl Session {
    pub async fn grant(&mut self) -> Result<GrantRsp> {
        let token = self.account_token.as_deref().ok_or(Error::SessionExpired)?;
        let body = GrantReq { token, app_code: grant_app_code(self.region), r#type: GrantType::Other.as_i64() };
        let url = format!("{}{}", hosts(self.region).account, GRANT);
        let rsp: GrantRsp = self.http.client.post(url).json(&body).send().await?.json().await?;
        if rsp.status == retcode::OK && !rsp.data.token.is_empty() {
            self.binding_token = Some(rsp.data.token.clone());
        }
        Ok(rsp)
    }

    pub async fn grant_info(&self) -> Result<GrantInfoRsp> {
        let token = self.account_token.as_deref().ok_or(Error::SessionExpired)?;
        let url = format!("{}{}{}", hosts(self.region).account, GRANT_INFO, crate::util::query(&[("token", token), ("appCode", grant_app_code(self.region))]));
        Ok(self.http.client.get(url).send().await?.json().await?)
    }

    pub async fn cancel_unbind_grant(&self) -> Result<StatusRsp> {
        let token = self.account_token.as_deref().ok_or(Error::SessionExpired)?;
        let body = OauthAppReq { token, app_code: grant_app_code(self.region) };
        let url = format!("{}{}", hosts(self.region).account, CANCEL_UNBIND_GRANT);
        Ok(self.http.client.post(url).json(&body).send().await?.json().await?)
    }

    pub async fn binding_list(&self, game: Game) -> Result<BindingListRsp> {
        let token = self.binding_token.as_deref().ok_or(Error::SessionExpired)?;
        let app = app_code(game).ok_or(Error::UnsupportedRegion)?;
        let url = format!("{}{}{}", hosts(self.region).binding, BINDING_LIST, crate::util::query(&[("token", token), ("appCode", app)]));
        Ok(self.http.client.get(url).send().await?.json().await?)
    }

    pub async fn token_by_uid(&self, uid: &str) -> Result<TokenRsp> {
        let token = self.binding_token.as_deref().ok_or(Error::SessionExpired)?;
        let body = TokenByUidReq { token, uid };
        let url = format!("{}{}", hosts(self.region).binding, TOKEN_BY_UID);
        Ok(self.http.client.post(url).json(&body).send().await?.json().await?)
    }

    pub async fn u8_token_by_uid(&mut self, uid: &str) -> Result<TokenRsp> {
        let token = self.binding_token.as_deref().ok_or(Error::SessionExpired)?;
        let body = TokenByUidReq { token, uid };
        let url = format!("{}{}", hosts(self.region).binding, U8_TOKEN_BY_UID);
        let rsp: TokenRsp = self.http.client.post(url).json(&body).send().await?.json().await?;
        if rsp.status == retcode::OK && !rsp.data.token.is_empty() {
            self.u8_token = Some(rsp.data.token.clone());
        }
        Ok(rsp)
    }

    pub async fn set_default_role(&self, game: Game, uid: &str, role_id: &str) -> Result<StatusRsp> {
        let token = self.binding_token.as_deref().ok_or(Error::SessionExpired)?;
        let app = app_code(game).ok_or(Error::UnsupportedRegion)?;
        let body = SetDefaultRoleReq { token, app_code: app, channel_master_id: self.channel_master_id, uid, role_id };
        let url = format!("{}{}", hosts(self.region).binding, SET_DEFAULT_ROLE);
        Ok(self.http.client.post(url).json(&body).send().await?.json().await?)
    }
}

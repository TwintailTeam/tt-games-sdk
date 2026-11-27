use super::*;
use crate::{Error, Result};

impl Session {
    pub async fn get_account_token_cookie(&self) -> Result<CookieStoreRsp> {
        let token = self.account_token.as_deref().ok_or(Error::SessionExpired)?;
        let cookie = format!("{}={}", ACCOUNT_TOKEN_COOKIE, crate::util::pct(token));
        let url = format!("{}{}", hosts(self.region).web_api, COOKIE_STORE_ACCOUNT_TOKEN);
        Ok(self.http.client.get(url).header("cookie", cookie).header("x-language", self.language.as_str()).send().await?.json().await?)
    }

    pub async fn set_account_token_cookie(&self) -> Result<CookieStoreRsp> {
        let token = self.account_token.as_deref().ok_or(Error::SessionExpired)?;
        let cookie = format!("{}={}", ACCOUNT_TOKEN_COOKIE, crate::util::pct(token));
        let url = format!("{}{}", hosts(self.region).web_api, COOKIE_STORE_ACCOUNT_TOKEN);
        Ok(self
            .http
            .client
            .post(url)
            .header("cookie", cookie)
            .header("x-language", self.language.as_str())
            .json(&CookieStoreReq { content: token })
            .send()
            .await?
            .json()
            .await?)
    }

    pub async fn delete_account_token_cookie(&self) -> Result<CookieStoreRsp> {
        let token = self.account_token.as_deref().ok_or(Error::SessionExpired)?;
        let cookie = format!("{}={}", ACCOUNT_TOKEN_COOKIE, crate::util::pct(token));
        let url = format!("{}{}", hosts(self.region).web_api, COOKIE_STORE_ACCOUNT_TOKEN);
        Ok(self.http.client.delete(url).header("cookie", cookie).header("x-language", self.language.as_str()).send().await?.json().await?)
    }
}

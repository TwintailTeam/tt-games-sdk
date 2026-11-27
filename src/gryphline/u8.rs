use super::*;
use crate::Result;

impl Session {
    pub async fn u8_token_by_channel_token(&mut self, app_id: &str, channel_master_id: &str, channel_token: &str) -> Result<TokenRsp> {
        let captcha = self.captcha.take();
        let body = U8TokenByChannelTokenReq { app_id, channel_master_id, channel_token, captcha: captcha.as_ref().and_then(GeeTestValidate::from_captcha) };
        let url = format!("{}{}", hosts(self.region).u8, U8_TOKEN_BY_CHANNEL_TOKEN);
        Ok(self.http.client.post(url).json(&body).send().await?.json().await?)
    }

    pub async fn u8_grant(&mut self, token: &str) -> Result<TokenRsp> {
        let captcha = self.captcha.take();
        let body = U8GrantReq { token, r#type: GrantType::Other.as_i64(), captcha: captcha.as_ref().and_then(GeeTestValidate::from_captcha) };
        let url = format!("{}{}", hosts(self.region).u8, U8_GRANT);
        let rsp: TokenRsp = self.http.client.post(url).json(&body).send().await?.json().await?;
        if rsp.status == retcode::OK && !rsp.data.token.is_empty() {
            self.u8_token = Some(rsp.data.token.clone());
        }
        Ok(rsp)
    }
}

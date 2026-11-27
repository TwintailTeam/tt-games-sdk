use super::*;
use crate::{Error, Result};

impl Session {
    pub async fn token_by_email_password(&mut self, email: &str, password: &str) -> Result<TokenRsp> {
        let captcha = self.captcha.take();
        let body = TokenByEmailPasswordReq { email, password, captcha: captcha.as_ref().and_then(GeeTestValidate::from_captcha) };
        let url = format!("{}{}", hosts(self.region).account, TOKEN_BY_EMAIL_PASSWORD);
        let rsp: TokenRsp = self.http.client.post(url).json(&body).send().await?.json().await?;
        if rsp.status == retcode::OK && !rsp.data.token.is_empty() {
            self.account_token = Some(rsp.data.token.clone());
        }
        Ok(rsp)
    }

    pub async fn token_by_phone_password(&mut self, phone: &str, password: &str) -> Result<TokenRsp> {
        let captcha = self.captcha.take();
        let body = TokenByPhonePasswordReq { phone, password, captcha: captcha.as_ref().and_then(GeeTestValidate::from_captcha) };
        let url = format!("{}{}", hosts(self.region).account, TOKEN_BY_PHONE_PASSWORD);
        let rsp: TokenRsp = self.http.client.post(url).json(&body).send().await?.json().await?;
        if rsp.status == retcode::OK && !rsp.data.token.is_empty() {
            self.account_token = Some(rsp.data.token.clone());
        }
        Ok(rsp)
    }

    pub async fn token_by_third_party_token(&mut self, provider: ThirdParty, channel_token: &str) -> Result<TokenRsp> {
        let captcha = self.captcha.take();
        let body =
            TokenByThirdPartyTokenReq { channel_id: provider.channel_id(), channel_token, captcha: captcha.as_ref().and_then(GeeTestValidate::from_captcha) };
        let url = format!("{}{}", hosts(self.region).account, TOKEN_BY_THIRD_PARTY_TOKEN);
        let rsp: TokenRsp = self.http.client.post(url).json(&body).send().await?.json().await?;
        if rsp.status == retcode::OK && !rsp.data.token.is_empty() {
            self.account_token = Some(rsp.data.token.clone());
        }
        Ok(rsp)
    }

    pub async fn send_email_code(&mut self, email: &str, code_type: EmailCodeType) -> Result<StatusRsp> {
        let captcha = self.captcha.take();
        let body = SendEmailCodeReq { email, r#type: code_type.as_i64(), captcha: captcha.as_ref().and_then(GeeTestValidate::from_captcha) };
        let url = format!("{}{}", hosts(self.region).account, SEND_EMAIL_CODE);
        Ok(self.http.client.post(url).json(&body).send().await?.json().await?)
    }

    pub async fn token_by_exchange_code(&mut self, code: &str) -> Result<TokenRsp> {
        let url = format!("{}{}", hosts(self.region).account, TOKEN_BY_EXCHANGE_CODE);
        let rsp: TokenRsp = self.http.client.post(url).json(&TokenByExchangeCodeReq { code }).send().await?.json().await?;
        if rsp.status == retcode::OK && !rsp.data.token.is_empty() {
            self.account_token = Some(rsp.data.token.clone());
        }
        Ok(rsp)
    }

    pub async fn exchange_code_by_token(&self) -> Result<ExchangeCodeRsp> {
        let token = self.account_token.as_deref().ok_or(Error::SessionExpired)?;
        let body = ExchangeCodeByTokenReq { token, source: EXCHANGE_SOURCE };
        let url = format!("{}{}", hosts(self.region).account, EXCHANGE_CODE_BY_TOKEN);
        Ok(self.http.client.post(url).json(&body).send().await?.json().await?)
    }

    pub async fn channel_token_by_code(&self, code: &str) -> Result<ChannelTokenRsp> {
        let url = format!("{}{}", hosts(self.region).account, CHANNEL_TOKEN_BY_CODE);
        Ok(self.http.client.post(url).json(&ChannelTokenByCodeReq { code }).send().await?.json().await?)
    }

    pub async fn register(&mut self, email: &str, password: &str, code: &str, email_subscription: bool) -> Result<TokenRsp> {
        let captcha = self.captcha.take();
        let body = RegisterReq { email, password, code, email_subscription, captcha: captcha.as_ref().and_then(GeeTestValidate::from_captcha) };
        let url = format!("{}{}", hosts(self.region).account, REGISTER);
        let rsp: TokenRsp = self.http.client.post(url).json(&body).send().await?.json().await?;
        if rsp.status == retcode::OK && !rsp.data.token.is_empty() {
            self.account_token = Some(rsp.data.token.clone());
        }
        Ok(rsp)
    }

    pub async fn forget_password(&mut self, email: &str, password: &str, code: &str) -> Result<StatusRsp> {
        let captcha = self.captcha.take();
        let body = ForgetPasswordReq { email, password, code, captcha: captcha.as_ref().and_then(GeeTestValidate::from_captcha) };
        let url = format!("{}{}", hosts(self.region).account, FORGET_PASSWORD);
        Ok(self.http.client.post(url).json(&body).send().await?.json().await?)
    }

    pub async fn basic(&self) -> Result<UserBasicRsp> {
        let token = self.account_token.as_deref().ok_or(Error::SessionExpired)?;
        let url = format!("{}{}{}", hosts(self.region).account, USER_BASIC, crate::util::query(&[("token", token)]));
        Ok(self.http.client.get(url).send().await?.json().await?)
    }

    pub async fn logout(&self) -> Result<StatusRsp> {
        let token = self.account_token.as_deref().ok_or(Error::SessionExpired)?;
        let url = format!("{}{}", hosts(self.region).account, LOGOUT);
        Ok(self.http.client.post(url).json(&LogoutReq { token }).send().await?.json().await?)
    }
}

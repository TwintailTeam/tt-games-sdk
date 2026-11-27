use super::*;
use crate::games::Game;
use crate::{Error, Result};

impl Session {
    pub async fn app_email_login(&mut self, game: Game, email: &str, password: &str) -> Result<EmailLoginRsp> {
        let captcha = self.captcha.take();
        let id = identity(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let scrambled = scramble_password(password);
        let mut fields = vec![
            ("__e__", "1"),
            ("channelId", id.channel_id),
            ("client_id", id.client_id),
            ("deviceNum", self.device_num.as_str()),
            ("email", email),
            ("password", scrambled.as_str()),
            ("platform", SDK_PLATFORM),
            ("productId", id.product_login),
            ("productKey", id.product_key),
            ("projectId", id.project_id),
            ("redirect_uri", "1"),
            ("response_type", RESPONSE_TYPE_CODE),
            ("sdkVersion", SDK_VERSION),
        ];
        let sign = sign_payload(&fields, id.app_key);
        fields.push(("sign", sign.as_str()));
        if let Some(crate::Captcha::GeeTest { lot_number, captcha_output, pass_token, gen_time, .. }) = captcha.as_ref() {
            fields.push(("geetestLotNumber", lot_number));
            fields.push(("geetestCaptchaOutput", captcha_output));
            fields.push(("geetestPassToken", pass_token));
            fields.push(("geetestGenTime", gen_time));
        }
        let url = format!("{}{}", SDK_BASE, EMAIL_LOGIN);
        let rsp: EmailLoginRsp = self
            .http
            .client
            .post(url)
            .header("Kr-Ver", SDK_VERSION)
            .header("Accept-Language", self.language.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?;
        if rsp.codes == retcode::SDK_OK {
            self.puid = rsp.id.clone();
            self.cuid = rsp.cuid.clone();
            self.user_name = rsp.username.clone();
            self.user_id = rsp.sdkuserid.clone();
        }
        Ok(rsp)
    }

    pub async fn web_email_login(&mut self, game: Game, email: &str, password: &str) -> Result<EmailLoginRsp> {
        let captcha = self.captcha.take();
        let id = web_identity(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let scrambled = scramble_password(password);
        let mut fields = vec![
            ("__e__", "1"),
            ("channelId", id.channel_id),
            ("client_id", id.client_id),
            ("deviceNum", self.device_num.as_str()),
            ("email", email),
            ("pack_mark", "1"),
            ("password", scrambled.as_str()),
            ("platform", WEB_PLATFORM),
            ("productId", id.product_id),
            ("projectId", id.project_id),
            ("redirect_uri", "1"),
            ("response_type", RESPONSE_TYPE_CODE),
            ("sdkVersion", WEB_VERSION),
            ("version", WEB_VERSION),
        ];
        if let Some(crate::Captcha::GeeTest { lot_number, captcha_output, pass_token, gen_time, .. }) = captcha.as_ref() {
            fields.push(("geetestLotNumber", lot_number));
            fields.push(("geetestCaptchaOutput", captcha_output));
            fields.push(("geetestPassToken", pass_token));
            fields.push(("geetestGenTime", gen_time));
        }
        let url = format!("{}{}", SDK_BASE, EMAIL_LOGIN);
        let rsp: EmailLoginRsp = self
            .http
            .client
            .post(url)
            .header("Kr-Ver", WEB_VERSION)
            .header("Accept-Language", self.language.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?;
        if rsp.codes == retcode::SDK_OK {
            self.puid = rsp.id.clone();
            self.cuid = rsp.cuid.clone();
            self.user_name = rsp.username.clone();
            self.user_id = rsp.sdkuserid.clone();
        }
        Ok(rsp)
    }

    pub async fn web_get_token(&mut self, game: Game, code: &str) -> Result<GetTokenRsp> {
        let id = web_identity(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let fields = vec![
            ("__e__", "1"),
            ("channelId", id.channel_id),
            ("client_id", id.client_id),
            ("client_secret", id.app_key),
            ("code", code),
            ("deviceNum", self.device_num.as_str()),
            ("grant_type", GRANT_TYPE_AUTH_CODE),
            ("pack_mark", "1"),
            ("platform", WEB_PLATFORM),
            ("productId", id.product_id),
            ("projectId", id.project_id),
            ("redirect_uri", "1"),
            ("response_type", RESPONSE_TYPE_CODE),
            ("sdkVersion", WEB_VERSION),
            ("version", WEB_VERSION),
        ];
        let url = format!("{}{}", SDK_BASE, GET_TOKEN);
        let rsp: GetTokenRsp = self
            .http
            .client
            .post(url)
            .header("Kr-Ver", WEB_VERSION)
            .header("Accept-Language", self.language.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?;
        if rsp.codes == retcode::SDK_OK && !rsp.access_token.is_empty() {
            self.access_token = rsp.access_token.clone();
        }
        Ok(rsp)
    }

    pub async fn web_send_email_code(&mut self, game: Game, email: &str) -> Result<SendEmailCodeRsp> {
        let challenge = self.captcha.take();
        let id = web_identity(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let mut fields = vec![
            ("__e__", "1"),
            ("actionType", ACTION_TYPE_REGISTER),
            ("channelId", id.channel_id),
            ("client_id", id.client_id),
            ("deviceNum", self.device_num.as_str()),
            ("emailTo", email),
            ("pack_mark", "1"),
            ("platform", WEB_PLATFORM),
            ("productId", id.product_id),
            ("projectId", id.project_id),
            ("redirect_uri", "1"),
            ("response_type", RESPONSE_TYPE_CODE),
            ("sdkVersion", WEB_VERSION),
            ("version", WEB_VERSION),
        ];
        if let Some(crate::Captcha::GeeTest { lot_number, captcha_output, pass_token, gen_time, .. }) = challenge.as_ref() {
            fields.push(("geetestLotNumber", lot_number));
            fields.push(("geetestCaptchaOutput", captcha_output));
            fields.push(("geetestPassToken", pass_token));
            fields.push(("geetestGenTime", gen_time));
        }
        Ok(self
            .http
            .client
            .post(SEND_EMAIL)
            .header("Kr-Ver", WEB_VERSION)
            .header("Accept-Language", self.language.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?)
    }

    pub async fn web_email_register(&mut self, game: Game, email: &str, email_code: &str, password: &str) -> Result<EmailLoginRsp> {
        let challenge = self.captcha.take();
        let id = web_identity(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let scrambled = scramble_password(password);
        let mut fields = vec![
            ("__e__", "1"),
            ("actionType", ACTION_TYPE_REGISTER),
            ("channelId", id.channel_id),
            ("client_id", id.client_id),
            ("deviceNum", self.device_num.as_str()),
            ("email", email),
            ("emailCode", email_code),
            ("pack_mark", "1"),
            ("password", scrambled.as_str()),
            ("platform", WEB_PLATFORM),
            ("productId", id.product_id),
            ("projectId", id.project_id),
            ("redirect_uri", "1"),
            ("response_type", RESPONSE_TYPE_CODE),
            ("sdkVersion", WEB_VERSION),
            ("version", WEB_VERSION),
        ];
        if let Some(crate::Captcha::GeeTest { lot_number, captcha_output, pass_token, gen_time, .. }) = challenge.as_ref() {
            fields.push(("geetestLotNumber", lot_number));
            fields.push(("geetestCaptchaOutput", captcha_output));
            fields.push(("geetestPassToken", pass_token));
            fields.push(("geetestGenTime", gen_time));
        }
        let url = format!("{}{}", SDK_BASE, EMAIL_REGISTER);
        let rsp: EmailLoginRsp = self
            .http
            .client
            .post(url)
            .header("Kr-Ver", WEB_VERSION)
            .header("Accept-Language", self.language.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?;
        if rsp.codes == retcode::SDK_OK {
            self.puid = rsp.id.clone();
            self.cuid = rsp.cuid.clone();
            self.user_name = rsp.username.clone();
            self.user_id = rsp.sdkuserid.clone();
        }
        Ok(rsp)
    }

    pub async fn auto_login(&mut self, game: Game, auto_token: &str) -> Result<AutoLoginRsp> {
        let id = identity(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let mut fields = vec![
            ("channelId", id.auto_channel_id),
            ("client_id", id.client_id),
            ("deviceNum", self.device_num.as_str()),
            ("productId", id.product_login),
            ("projectId", id.project_id),
            ("redirect_uri", "1"),
            ("response_type", RESPONSE_TYPE_CODE),
            ("sdkVersion", SDK_VERSION),
            ("token", auto_token),
        ];
        let sign = sign_payload(&fields, id.app_key);
        fields.push(("sign", sign.as_str()));
        let url = format!("{}{}", SDK_BASE, AUTO_LOGIN);
        let rsp: AutoLoginRsp = self
            .http
            .client
            .post(url)
            .header("Kr-Ver", SDK_VERSION)
            .header("Accept-Language", self.language.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?;
        if rsp.codes == retcode::SDK_OK {
            self.puid = rsp.id.clone();
            self.cuid = rsp.cuid.clone();
            self.user_name = rsp.username.clone();
            self.user_id = rsp.sdkuserid.clone();
        }
        Ok(rsp)
    }

    pub async fn app_get_token(&mut self, game: Game, code: &str) -> Result<GetTokenRsp> {
        let id = identity(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let mut fields = vec![
            ("client_id", id.client_id),
            ("client_secret", id.app_key),
            ("code", code),
            ("deviceNum", self.device_num.as_str()),
            ("grant_type", GRANT_TYPE_AUTH_CODE),
            ("productId", id.product_token),
            ("projectId", id.project_id),
            ("redirect_uri", "1"),
            ("response_type", RESPONSE_TYPE_CODE),
        ];
        let sign = sign_payload(&fields, id.app_key);
        fields.push(("sign", sign.as_str()));
        let url = format!("{}{}", SDK_BASE, GET_TOKEN);
        let rsp: GetTokenRsp = self
            .http
            .client
            .post(url)
            .header("Kr-Ver", SDK_VERSION)
            .header("Accept-Language", self.language.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?;
        if rsp.codes == retcode::SDK_OK && !rsp.access_token.is_empty() {
            self.access_token = rsp.access_token.clone();
        }
        Ok(rsp)
    }

    pub async fn generate_oauth_code(&self, game: Game) -> Result<OauthCodeRsp> {
        let id = identity(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let mut fields = vec![
            ("access_token", self.access_token.as_str()),
            ("client_id", id.client_id),
            ("client_secret", id.app_key),
            ("deviceNum", self.device_num.as_str()),
            ("productId", id.product_token),
            ("projectId", id.project_id),
            ("redirect_uri", "1"),
            ("scope", OAUTH_SCOPE_LAUNCHER),
        ];
        let sign = sign_payload(&fields, id.app_key);
        fields.push(("sign", sign.as_str()));
        let url = format!("{}{}", SDK_BASE, OAUTH_CODE);
        Ok(self
            .http
            .client
            .post(url)
            .header("Kr-Ver", SDK_VERSION)
            .header("Accept-Language", self.language.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?)
    }

    pub async fn send_sms_code(&mut self, mobile: &str) -> Result<SmsCodeRsp> {
        if self.region != Region::China {
            return Err(Error::UnsupportedRegion);
        }
        let challenge = self.captcha.take();
        let geetest = match challenge.as_ref() {
            Some(crate::Captcha::GeeTest { lot_number, captcha_output, pass_token, gen_time, .. }) => {
                serde_json::json!({ "lot_number": lot_number, "captcha_output": captcha_output, "pass_token": pass_token, "gen_time": gen_time }).to_string()
            }
            _ => String::new(),
        };
        let fields = vec![("mobile", mobile), ("geeTestData", geetest.as_str())];
        let url = format!("{}{}", KUROBBS_BASE, GET_SMS_CODE);
        Ok(self
            .http
            .client
            .post(url)
            .header("source", KURO_SOURCE)
            .header("version", KURO_VERSION)
            .header("devCode", self.device_num.as_str())
            .header("distinct_id", self.device_num.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded;charset=utf-8")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?)
    }

    pub async fn sms_login(&mut self, mobile: &str, code: &str) -> Result<SdkLoginCnRsp> {
        if self.region != Region::China {
            return Err(Error::UnsupportedRegion);
        }
        let fields = vec![("mobile", mobile), ("code", code)];
        let url = format!("{}{}", KUROBBS_BASE, SDK_LOGIN_CN);
        let rsp: SdkLoginCnRsp = self
            .http
            .client
            .post(url)
            .header("source", KURO_SOURCE)
            .header("version", KURO_VERSION)
            .header("devCode", self.device_num.as_str())
            .header("distinct_id", self.device_num.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded;charset=utf-8")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?;
        if rsp.success && !rsp.data.token.is_empty() {
            self.token = rsp.data.token.clone();
            self.user_id = rsp.data.user_id.clone();
            self.user_name = rsp.data.username.clone();
        }
        Ok(rsp)
    }

    pub async fn find_default_role(&self, game: Game) -> Result<DefaultRoleRsp> {
        if self.region != Region::China {
            return Err(Error::UnsupportedRegion);
        }
        let game_id = kurobbs_game_id(game).ok_or(Error::UnsupportedRegion)?;
        let fields = vec![("gameId", game_id)];
        let url = format!("{}{}", KUROBBS_BASE, FIND_DEFAULT_ROLE);
        Ok(self
            .http
            .client
            .post(url)
            .header("source", KURO_SOURCE)
            .header("version", KURO_VERSION)
            .header("devCode", self.device_num.as_str())
            .header("distinct_id", self.device_num.as_str())
            .header("token", self.token.as_str())
            .header("Content-Type", "application/x-www-form-urlencoded;charset=utf-8")
            .body(crate::util::form(&fields))
            .send()
            .await?
            .json()
            .await?)
    }
}

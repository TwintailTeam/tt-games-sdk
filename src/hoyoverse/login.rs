use super::*;
use crate::{Error, Region, Result};

impl Session {
    pub async fn app_login_by_password(&mut self, account: &str, password: &str) -> Result<LoginRsp> {
        let captcha = self.captcha.take();
        let body = AppLoginByPasswordReq { account: encrypt(self.key(), account.trim())?, password: encrypt(self.key(), password)? };
        let raw = serde_json::to_string(&body)?;
        let path = match self.region {
            Region::Global => LOGIN_BY_PASSWORD,
            Region::China => CN_LOGIN_BY_PASSWORD,
        };
        let url = format!("{}{}", hosts(self.region).passport, path);
        let ds_header = match self.region {
            Region::Global => ds_app_login(&raw),
            Region::China => ds1(DS_SALT_CN_SIGNIN),
        };
        let req = match self.region {
            Region::Global => self
                .http
                .client
                .post(url)
                .header("x-rpc-app_id", &self.app_id)
                .header("x-rpc-client_type", "2")
                .header("x-rpc-aigis_v4", "true")
                .header("x-rpc-app_version", APP_VERSION)
                .header("x-rpc-sdk_version", "2.2.0"),
            Region::China => self
                .http
                .client
                .post(url)
                .header("x-rpc-app_id", CN_APP_ID)
                .header("x-rpc-client_type", "4")
                .header("x-rpc-source", "v2.webLogin")
                .header("x-rpc-device_fp", CN_DEVICE_FP)
                .header("x-rpc-device_model", CN_DEVICE_MODEL)
                .header("x-rpc-device_name", CN_DEVICE_NAME)
                .header("x-rpc-game_biz", "bbs_cn")
                .header("x-rpc-sdk_version", "2.31.0"),
        };
        let mut req = req.header("x-rpc-device_id", &self.device_id).header("ds", ds_header).header("content-type", "application/json").body(raw);
        if let Some(crate::Captcha::Aigis { aigis, verify }) = captcha.as_ref() {
            if !aigis.is_empty() {
                req = req.header("x-rpc-aigis", aigis);
            }
            if !verify.is_empty() {
                req = req.header("x-rpc-verify", verify);
            }
        }
        let resp = req.send().await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: LoginRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        apply_login(self, &rsp.data);
        Ok(rsp)
    }

    pub async fn web_login_by_password(&mut self, account: &str, password: &str) -> Result<LoginRsp> {
        let captcha = self.captcha.take();
        let body = WebLoginByPasswordReq {
            account: encrypt(self.key(), account.trim())?,
            password: encrypt(self.key(), password)?,
            token_type: match self.region {
                Region::Global => Some(TOKEN_TYPE_COOKIE_LTOKEN),
                Region::China => None,
            },
        };
        let path = match self.region {
            Region::Global => WEB_LOGIN_BY_PASSWORD,
            Region::China => CN_WEB_LOGIN_BY_PASSWORD,
        };
        let url = format!("{}{}", hosts(self.region).web_login, path);
        let req = match self.region {
            Region::Global => self
                .http
                .client
                .post(url)
                .header("x-rpc-app_id", PLATFORM_APP_ID)
                .header("x-rpc-client_type", "4")
                .header("Origin", "https://account.hoyolab.com")
                .header("Referer", "https://account.hoyolab.com/")
                .header("x-rpc-device_id", &self.device_id),
            Region::China => self
                .http
                .client
                .post(url)
                .header("x-rpc-app_id", CN_APP_ID)
                .header("x-rpc-client_type", "4")
                .header("x-rpc-source", "v2.webLogin")
                .header("x-rpc-device_fp", CN_DEVICE_FP)
                .header("x-rpc-device_id", CN_DEVICE_ID)
                .header("x-rpc-device_model", CN_DEVICE_MODEL)
                .header("x-rpc-device_name", CN_DEVICE_NAME)
                .header("x-rpc-game_biz", "bbs_cn")
                .header("x-rpc-sdk_version", "2.31.0")
                .header("ds", ds1(DS_SALT_CN_SIGNIN)),
        };
        let mut req = req.json(&body);
        if let Some(crate::Captcha::Aigis { aigis, verify }) = captcha.as_ref() {
            if !aigis.is_empty() {
                req = req.header("x-rpc-aigis", aigis);
            }
            if !verify.is_empty() {
                req = req.header("x-rpc-verify", verify);
            }
        }
        let resp = req.send().await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: LoginRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        apply_login(self, &rsp.data);
        Ok(rsp)
    }

    pub async fn app_login_by_third_party(&mut self, kind: ThirdParty, token: &str) -> Result<LoginRsp> {
        let captcha = self.captcha.take();
        let body = AppLoginByThirdPartyReq { thirdparty_type: kind.as_str(), token };
        let url = format!("{}{}", self.base(), LOGIN_BY_THIRD_PARTY);
        let resp = rpc(self, self.http.client.post(url), captcha.as_ref()).json(&body).send().await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: LoginRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        apply_login(self, &rsp.data);
        Ok(rsp)
    }

    pub async fn app_login_by_auth_ticket(&mut self, ticket: &str) -> Result<LoginRsp> {
        let captcha = self.captcha.take();
        let url = format!("{}{}", self.base(), LOGIN_BY_AUTH_TICKET);
        let resp = rpc(self, self.http.client.post(url), captcha.as_ref()).json(&AppLoginByAuthTicketReq { ticket }).send().await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: LoginRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        apply_login(self, &rsp.data);
        Ok(rsp)
    }

    pub async fn create_login_captcha(&mut self, mobile: &str, area_code: &str) -> Result<CreateLoginCaptchaRsp> {
        if self.region != Region::China {
            return Err(Error::UnsupportedRegion);
        }
        let challenge = self.captcha.take();
        let body = CreateLoginCaptchaReq { mobile: encrypt(self.key(), mobile.trim())?, area_code: encrypt(self.key(), area_code)? };
        let url = format!("{}{}", hosts(self.region).web_login, CN_MOBILE_OTP);
        let mut req = self
            .http
            .client
            .post(url)
            .header("x-rpc-app_id", CN_APP_ID)
            .header("x-rpc-client_type", "4")
            .header("x-rpc-source", "v2.webLogin")
            .header("x-rpc-device_fp", CN_DEVICE_FP)
            .header("x-rpc-device_id", CN_DEVICE_ID)
            .header("x-rpc-device_model", CN_DEVICE_MODEL)
            .header("x-rpc-device_name", CN_DEVICE_NAME)
            .header("x-rpc-game_biz", "bbs_cn")
            .header("x-rpc-sdk_version", "2.31.0")
            .header("ds", ds1(DS_SALT_CN_SIGNIN))
            .json(&body);
        if let Some(crate::Captcha::Aigis { aigis, verify }) = challenge.as_ref() {
            if !aigis.is_empty() {
                req = req.header("x-rpc-aigis", aigis);
            }
            if !verify.is_empty() {
                req = req.header("x-rpc-verify", verify);
            }
        }
        let resp = req.send().await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: CreateLoginCaptchaRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        Ok(rsp)
    }

    pub async fn login_by_mobile_captcha(&mut self, mobile: &str, area_code: &str, captcha: &str) -> Result<LoginRsp> {
        if self.region != Region::China {
            return Err(Error::UnsupportedRegion);
        }
        let challenge = self.captcha.take();
        let body = LoginByMobileCaptchaReq { mobile: encrypt(self.key(), mobile.trim())?, area_code: encrypt(self.key(), area_code)?, captcha };
        let url = format!("{}{}", hosts(self.region).web_login, CN_LOGIN_BY_MOBILE_CAPTCHA);
        let mut req = self
            .http
            .client
            .post(url)
            .header("x-rpc-app_id", CN_APP_ID)
            .header("x-rpc-client_type", "4")
            .header("x-rpc-source", "v2.webLogin")
            .header("x-rpc-device_fp", CN_DEVICE_FP)
            .header("x-rpc-device_id", CN_DEVICE_ID)
            .header("x-rpc-device_model", CN_DEVICE_MODEL)
            .header("x-rpc-device_name", CN_DEVICE_NAME)
            .header("x-rpc-game_biz", "bbs_cn")
            .header("x-rpc-sdk_version", "2.31.0")
            .header("ds", ds1(DS_SALT_CN_SIGNIN))
            .json(&body);
        if let Some(crate::Captcha::Aigis { aigis, verify }) = challenge.as_ref() {
            if !aigis.is_empty() {
                req = req.header("x-rpc-aigis", aigis);
            }
            if !verify.is_empty() {
                req = req.header("x-rpc-verify", verify);
            }
        }
        let resp = req.send().await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: LoginRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        apply_login(self, &rsp.data);
        Ok(rsp)
    }

    pub async fn is_mobile_registrable(&self, mobile: &str) -> Result<IsMobileRegistrableRsp> {
        if self.region != Region::China {
            return Err(Error::UnsupportedRegion);
        }
        let url = format!("{}{}", IS_MOBILE_REGISTRABLE, crate::util::query(&[("mobile", mobile)]));
        Ok(self.http.client.get(url).send().await?.json().await?)
    }

    pub async fn create_qr_login(&self) -> Result<CreateQRLoginRsp> {
        if self.region != Region::China {
            return Err(Error::UnsupportedRegion);
        }
        let url = format!("{}{}", hosts(self.region).web_login, CN_CREATE_QR_LOGIN);
        let req = self
            .http
            .client
            .post(url)
            .header("x-rpc-app_id", CN_APP_ID)
            .header("x-rpc-client_type", "4")
            .header("x-rpc-game_biz", "bbs_cn")
            .header("x-rpc-device_fp", QRCODE_DEVICE_FP)
            .header("x-rpc-device_id", QRCODE_DEVICE_ID);
        Ok(req.send().await?.json().await?)
    }

    pub async fn query_qr_login_status(&self, ticket: &str) -> Result<QueryQRLoginStatusRsp> {
        if self.region != Region::China {
            return Err(Error::UnsupportedRegion);
        }
        let url = format!("{}{}", hosts(self.region).web_login, CN_QUERY_QR_LOGIN);
        let req = self
            .http
            .client
            .post(url)
            .header("x-rpc-app_id", CN_APP_ID)
            .header("x-rpc-client_type", "4")
            .header("x-rpc-game_biz", "bbs_cn")
            .header("x-rpc-device_fp", QRCODE_DEVICE_FP)
            .header("x-rpc-device_id", QRCODE_DEVICE_ID)
            .json(&QueryQRLoginStatusReq { ticket });
        Ok(req.send().await?.json().await?)
    }

    pub async fn qrcode_fetch(&self, biz: &str, sdk_app_id: &str) -> Result<QrcodeFetchRsp> {
        let body = QrcodeFetchReq { app_id: sdk_app_id, device: &self.device_id };
        let url = format!("{}/{}{}", self.base(), biz, qrcode::FETCH);
        let resp = rpc(self, self.http.client.post(url), None).json(&body).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn qrcode_query(&self, biz: &str, sdk_app_id: &str, ticket: &str) -> Result<QrcodeQueryRsp> {
        let body = QrcodeQueryReq { app_id: sdk_app_id, device: &self.device_id, ticket };
        let url = format!("{}/{}{}", self.base(), biz, qrcode::QUERY);
        let resp = rpc(self, self.http.client.post(url), None).json(&body).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn register_by_email(&mut self, action_ticket: &str, email: &str, password: &str, marketing_status: i64) -> Result<LoginRsp> {
        let captcha = self.captcha.take();
        let body = RegisterByEmailReq {
            action_ticket,
            email: encrypt(self.key(), email.trim())?,
            password: encrypt(self.key(), password)?,
            token_type: TOKEN_TYPE_STOKEN,
            marketing_status,
        };
        let url = format!("{}{}", self.base(), REGISTER_BY_EMAIL);
        let resp = rpc(self, self.http.client.post(url), captcha.as_ref()).json(&body).send().await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: LoginRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        apply_login(self, &rsp.data);
        Ok(rsp)
    }

    pub async fn reactivate_account(&mut self, action_ticket: &str) -> Result<LoginRsp> {
        let captcha = self.captcha.take();
        let url = format!("{}{}", self.base(), REACTIVATE_ACCOUNT);
        let req = rpc(self, self.http.client.post(url), captcha.as_ref()).header("x-rpc-acc_reactivate", "1").json(&ReactivateAccountReq { action_ticket });
        let resp = req.send().await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: LoginRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        apply_login(self, &rsp.data);
        Ok(rsp)
    }

    pub async fn logout(&self) -> Result<LogoutRsp> {
        let body =
            LogoutReq { mid: &self.mid, token: LogoutToken { token: self.stoken.as_deref().ok_or(Error::SessionExpired)?, token_type: TOKEN_TYPE_STOKEN } };
        let url = format!("{}{}", self.base(), LOGOUT);
        let resp = rpc(self, self.http.client.post(url), None).json(&body).send().await?;
        Ok(resp.json().await?)
    }

    pub async fn web_logout(&self) -> Result<LogoutRsp> {
        let url = format!("{}{}", self.base(), WEB_LOGOUT);
        let req = rpc(self, self.http.client.post(url), None).header("Cookie", account_cookie(self)).json(&serde_json::json!({}));
        Ok(req.send().await?.json().await?)
    }

    pub async fn bind_third_party_by_cookie_token(&self, action_ticket: &str, kind: ThirdParty, token: &str) -> Result<ThirdPartyBindingRsp> {
        let body = BindThirdPartyReq { action_ticket, thirdparty_type: kind.as_str(), token };
        let url = format!("{}{}", self.base(), BIND_THIRD_PARTY);
        let req = rpc(self, self.http.client.post(url), None).header("Cookie", account_cookie(self)).json(&body);
        Ok(req.send().await?.json().await?)
    }

    pub async fn unbind_third_party_by_cookie_token(&self, action_ticket: &str, kind: ThirdParty, token: Option<&str>) -> Result<ThirdPartyBindingRsp> {
        let body = BindThirdPartyReq { action_ticket, thirdparty_type: kind.as_str(), token: token.unwrap_or_default() };
        let url = format!("{}{}", self.base(), UNBIND_THIRD_PARTY);
        let req = rpc(self, self.http.client.post(url), None).header("Cookie", account_cookie(self)).json(&body);
        Ok(req.send().await?.json().await?)
    }

    pub async fn unbind_mobile(&self, action_ticket: &str) -> Result<LogoutRsp> {
        let url = format!("{}{}", self.base(), UNBIND_MOBILE);
        let req = rpc(self, self.http.client.post(url), None).header("Cookie", account_cookie(self)).json(&UnbindMobileReq { action_ticket });
        Ok(req.send().await?.json().await?)
    }

    pub fn cross_login_start_url(&self, dest: &str) -> String { format!("{}{}{}", self.base(), CROSS_LOGIN_START, crate::util::query(&[("dest", dest)])) }

    pub fn cross_logout_url(&self, dest: &str) -> String { format!("{}{}{}", self.base(), CROSS_LOGOUT, crate::util::query(&[("dest", dest)])) }
}

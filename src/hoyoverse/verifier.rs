use super::*;
use crate::Result;

impl Session {
    pub async fn verify_action_ticket_partly(&self, action_ticket: &str, email_captcha: &str) -> Result<VerifyActionTicketPartlyRsp> {
        let body = VerifyActionTicketPartlyReq { action_type: ActionType::VerifyComponent.as_str(), action_ticket, email_captcha, verify_method: 2 };
        let url = format!("{}{}", hosts(self.region).passport, VERIFY_ACTION_TICKET_PARTLY);
        Ok(self.http.client.post(url).header("x-rpc-app_id", PLATFORM_APP_ID).header("x-rpc-client_type", "2").json(&body).send().await?.json().await?)
    }

    pub async fn create_action_ticket(&self, action_type: ActionType, account: &str) -> Result<CreateActionTicketRsp> {
        let body = CreateActionTicketReq { action_type: action_type.as_str(), account: encrypt(self.key(), account.trim())? };
        let url = format!("{}{}", self.base(), CREATE_ACTION_TICKET);
        Ok(rpc(self, self.http.client.post(url), None).json(&body).send().await?.json().await?)
    }

    pub async fn get_action_ticket_info(&self, action_type: ActionType, action_ticket: &str) -> Result<GetActionTicketInfoRsp> {
        let body = GetActionTicketInfoReq { action_type: action_type.as_str(), action_ticket };
        let url = format!("{}{}", self.base(), GET_ACTION_TICKET_INFO);
        Ok(rpc(self, self.http.client.post(url), None).json(&body).send().await?.json().await?)
    }

    pub async fn verify_action_ticket(
        &self,
        action_type: ActionType,
        action_ticket: &str,
        email: Option<&str>,
        email_captcha: &str,
        mobile_captcha: &str,
        verify_method_combination: &VerifyMethodCombination,
    ) -> Result<VerifyActionTicketRsp> {
        let email = match email {
            Some(address) => encrypt(self.key(), address.trim())?,
            None => String::new(),
        };
        let body = VerifyActionTicketReq { action_type: action_type.as_str(), action_ticket, email, email_captcha, mobile_captcha, verify_method_combination };
        let url = format!("{}{}", self.base(), VERIFY_ACTION_TICKET);
        Ok(rpc(self, self.http.client.post(url), None).json(&body).send().await?.json().await?)
    }

    pub async fn create_email_captcha_by_action_ticket(
        &mut self,
        action_type: ActionType,
        action_ticket: &str,
        email: Option<&str>,
    ) -> Result<CreateEmailCaptchaByActionTicketRsp> {
        let captcha = self.captcha.take();
        let email = match email {
            Some(address) => encrypt(self.key(), address.trim())?,
            None => String::new(),
        };
        let body = CreateEmailCaptchaByActionTicketReq { action_type: action_type.as_str(), action_ticket, email };
        let url = format!("{}{}", self.base(), CREATE_EMAIL_CAPTCHA);
        let resp = rpc(self, self.http.client.post(url), captcha.as_ref()).json(&body).send().await?;
        let (aigis, verify) = challenge_headers(&resp);
        let mut rsp: CreateEmailCaptchaByActionTicketRsp = resp.json().await?;
        (rsp.aigis, rsp.verify) = (aigis, verify);
        Ok(rsp)
    }

    pub async fn age_gate_load_ticket(&self, payload: Option<&str>) -> Result<AgeGateLoadTicketRsp> {
        let q = payload.map(|p| crate::util::query(&[("payload", p)])).unwrap_or_default();
        let url = format!("{}{}{q}", self.base(), AGE_GATE_LOAD_TICKET);
        Ok(rpc(self, self.http.client.get(url), None).send().await?.json().await?)
    }

    pub async fn create_by_smart_captcha_ticket(&self, ticket: &str) -> Result<CreateBySmartCaptchaTicketRsp> {
        let url = format!("{}{}", self.base(), CREATE_BY_SMART_CAPTCHA);
        Ok(rpc(self, self.http.client.post(url), None).json(&CreateBySmartCaptchaTicketReq { ticket }).send().await?.json().await?)
    }

    pub async fn check_smart_captcha(&self, ticket: &str, check_data: String) -> Result<CheckSmartCaptchaRsp> {
        let url = format!("{}{}", self.base(), CHECK_SMART_CAPTCHA);
        Ok(rpc(self, self.http.client.post(url), None).json(&CheckSmartCaptchaReq { ticket, check_data }).send().await?.json().await?)
    }
}

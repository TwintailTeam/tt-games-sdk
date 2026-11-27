use super::*;
use crate::{Error, Result};

impl Session {
    pub async fn grant_cred_code(&self) -> Result<GrantRsp> {
        let token = self.account_token.as_deref().ok_or(Error::SessionExpired)?;
        let body = GrantReq { token, app_code: cred_app_code(self.region), r#type: GrantType::Client.as_i64() };
        let url = format!("{}{}", hosts(self.region).account, GRANT);
        Ok(self.http.client.post(url).json(&body).send().await?.json().await?)
    }

    pub async fn generate_cred_by_code(&mut self, code: &str) -> Result<CredRsp> {
        let body = GenerateCredReq { kind: CRED_KIND, code };
        let url = format!("{}{}", hosts(self.region).zonai, generate_cred_path(self.region));
        let rsp: CredRsp = self.http.client.post(url).json(&body).send().await?.json().await?;
        if rsp.code == retcode::OK && !rsp.data.cred.is_empty() {
            self.cred = Some(rsp.data.cred.clone());
        }
        Ok(rsp)
    }
}

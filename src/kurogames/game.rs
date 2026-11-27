use super::*;
use crate::Result;

impl Session {
    pub async fn query_player_info(&self, oauth_code: &str) -> Result<LauncherRsp> {
        let url = format!("{}{}", LAUNCHER_BASE, QUERY_PLAYER_INFO);
        let body = QueryPlayerInfoReq { oauth_code };
        Ok(self.http.client.post(url).json(&body).send().await?.json().await?)
    }

    pub async fn query_role(&self, oauth_code: &str, player_id: i64, region: &str) -> Result<LauncherRsp> {
        let url = format!("{}{}", LAUNCHER_BASE, QUERY_ROLE);
        let body = QueryRoleReq { oauth_code, player_id, region };
        Ok(self.http.client.post(url).json(&body).send().await?.json().await?)
    }
}

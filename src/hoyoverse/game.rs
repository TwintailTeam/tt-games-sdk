use super::*;
use crate::games::Game;
use crate::{Error, Result};

impl Session {
    pub async fn risky_check(&self, game: Game, action: RiskyAction, username: Option<&str>) -> Result<RiskyCheckRsp> {
        let sdk = game_sdk(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let body = RiskyCheckReq { action_type: action.as_str(), api_name: action.api_name(), username: username.unwrap_or_default() };
        let url = format!("{}{}", hosts(self.region).game_account, RISKY_CHECK);
        let req = game_headers(self.http.client.post(url), sdk.game_biz).json(&body);
        Ok(req.send().await?.json().await?)
    }

    pub async fn shield_login(&self, game: Game, account: &str, password: &str, risky: &str) -> Result<ShieldLoginRsp> {
        let sdk = game_sdk(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let body = ShieldLoginReq { account, password: encrypt(GAME_LOGIN_KEY, password)?, is_crypto: true };
        let req = game_headers(self.http.client.post(sdk.shield_login), sdk.game_biz).header("x-rpc-risky", risky).json(&body);
        Ok(req.send().await?.json().await?)
    }

    pub async fn pre_grant_by_ticket(&self, game: Game, action_ticket: &str, risky: &str) -> Result<PreGrantByTicketRsp> {
        let sdk = game_sdk(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let device = GrantDevice { device_model: "iPhone15,4", device_id: GAME_DEVICE_ID, client: 1, device_name: "iPhone" };
        let body = PreGrantByTicketReq { way: "Way_Email", action_ticket, device };
        let url = format!("{}{}", hosts(self.region).game_account, PRE_GRANT_TICKET);
        let req = game_headers(self.http.client.post(url), sdk.game_biz).header("x-rpc-language", "en").header("x-rpc-risky", risky).json(&body);
        Ok(req.send().await?.json().await?)
    }

    pub async fn device_grant(&self, game: Game, code: &str, action_ticket: &str) -> Result<DeviceGrantRsp> {
        let sdk = game_sdk(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let url = format!("{}{}", hosts(self.region).game_account, DEVICE_GRANT);
        let req = game_headers(self.http.client.post(url), sdk.game_biz).header("x-rpc-language", "en").json(&DeviceGrantReq { code, ticket: action_ticket });
        Ok(req.send().await?.json().await?)
    }

    pub async fn game_login(&self, game: Game, uid: &str, game_token: &str) -> Result<GameLoginRsp> {
        let sdk = game_sdk(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let data = serde_json::json!({ "uid": uid, "token": game_token, "guest": false }).to_string();
        let channel = "1";
        let sign = game_sign(&[("channel_id", channel), ("device", GAME_DEVICE_ID), ("app_id", sdk.app_id), ("data", &data)], sdk.app_key);
        let body = GameLoginReq { channel_id: 1, device: GAME_DEVICE_ID, app_id: sdk.app_id, data, sign };
        let req = game_headers(self.http.client.post(sdk.game_login), sdk.game_biz).json(&body);
        Ok(req.send().await?.json().await?)
    }
}

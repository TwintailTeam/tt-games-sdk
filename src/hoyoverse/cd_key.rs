use super::*;
use crate::games::Game;
use crate::{Error, Region, Result};

impl Session {
    pub async fn web_exchange_cdkey(&self, game: Game, role: &Role, cdkey: &str, authkey: &str, game_version: &str) -> Result<WebExchangeCdkeyRsp> {
        let lang = self.language.split('-').next().unwrap_or(&self.language);
        match self.region {
            Region::Global => {
                let api = cdkey_api(game).ok_or(Error::UnsupportedRegion)?;
                let cookie_token = self.cookie_token.as_deref().ok_or(Error::SessionExpired)?;
                let t = crate::util::now_ms() / 1000;
                let req = if api.post {
                    let body = crate::util::form(&[
                        ("cdkey", cdkey),
                        ("device_uuid", &crate::util::gen_id()),
                        ("game_biz", &role.game_biz),
                        ("lang", lang),
                        ("platform", CLIENT_TYPE),
                        ("region", &role.region),
                        ("t", &t.to_string()),
                        ("uid", &role.game_uid),
                    ]);
                    self.http.client.post(api.url).header("Content-Type", "application/x-www-form-urlencoded").body(body)
                } else {
                    let query = crate::util::query(&[
                        ("uid", role.game_uid.as_str()),
                        ("region", role.region.as_str()),
                        ("lang", lang),
                        ("cdkey", cdkey),
                        ("game_biz", role.game_biz.as_str()),
                    ]);
                    self.http.client.get(format!("{}{}", api.url, query))
                };
                let req = req
                    .header("Origin", api.origin)
                    .header("Referer", format!("{}/", api.origin))
                    .header("Cookie", cookie_token_cookie(&self.aid, &self.mid, cookie_token));
                Ok(req.send().await?.json().await?)
            }
            Region::China => {
                let host = cn_cdkey_host(game).ok_or(Error::UnsupportedRegion)?;
                let query = crate::util::query(&[
                    ("sign_type", "2"),
                    ("auth_appid", AuthAppId::Apicdkey.as_str()),
                    ("authkey_ver", "1"),
                    ("authkey", &crate::util::pct_decode(authkey)),
                    ("cdkey", cdkey),
                    ("game_biz", role.game_biz.as_str()),
                    ("lang", lang),
                    ("device_type", "pc"),
                    ("plat_type", "pc"),
                    ("game_version", game_version),
                ]);
                let url = format!("{host}/common/apicdkey/api/exchangeCdkey{query}");
                Ok(self.http.client.get(url).send().await?.json().await?)
            }
        }
    }
}

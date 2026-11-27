use super::*;
use crate::games::Game;
use crate::{Error, Result};

impl Session {
    pub async fn gacha_log(&self, game: Game, authkey: &str, gacha_type: GachaType, end_id: &str, size: &str) -> Result<GachaLogRsp> {
        let api = gacha_api(game, self.region).ok_or(Error::UnsupportedRegion)?;
        if api.base.is_empty() {
            return Err(Error::UnsupportedRegion);
        }
        let lang = self.language.split('-').next().unwrap_or(&self.language);
        let query = crate::util::query(&[
            ("authkey_ver", "1"),
            ("authkey", &crate::util::pct_decode(authkey)),
            ("lang", lang),
            ("game_biz", api.game_biz),
            ("gacha_type", gacha_type.as_str()),
            ("real_gacha_type", gacha_type.as_str()),
            ("size", size),
            ("end_id", end_id),
        ]);
        let url = format!("{}getGachaLog{}", api.base, query);
        Ok(self.http.client.get(url).send().await?.json().await?)
    }
}

use super::*;
use crate::games::Game;
use crate::{Error, Result};

impl Session {
    pub async fn gacha_char_meta(&self, game: Game, token: &str, server_id: &str) -> Result<CharMetaRsp> {
        let host = gacha_host(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let query = crate::util::query(&[("token", token), ("server_id", server_id), ("lang", self.language.as_str())]);
        let url = format!("{}{}{}", host, GACHA_CHAR_META, query);
        Ok(self.http.client.get(url).send().await?.json().await?)
    }

    pub async fn gacha_char_record(&self, game: Game, token: &str, server_id: &str, pool_type: CharPoolType, seq_id: &str) -> Result<CharRecordRsp> {
        let host = gacha_host(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let mut params = vec![("token", token), ("server_id", server_id), ("pool_type", pool_type.as_str()), ("lang", self.language.as_str())];
        if !seq_id.is_empty() {
            params.push(("seq_id", seq_id));
        }
        let url = format!("{}{}{}", host, GACHA_CHAR_RECORD, crate::util::query(&params));
        Ok(self.http.client.get(url).send().await?.json().await?)
    }

    pub async fn gacha_weapon_pools(&self, game: Game, token: &str, server_id: &str) -> Result<WeaponPoolRsp> {
        let host = gacha_host(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let query = crate::util::query(&[("token", token), ("server_id", server_id), ("lang", self.language.as_str())]);
        let url = format!("{}{}{}", host, GACHA_WEAPON_POOL, query);
        Ok(self.http.client.get(url).send().await?.json().await?)
    }

    pub async fn gacha_weapon_record(&self, game: Game, token: &str, server_id: &str, pool_id: &str, seq_id: &str) -> Result<WeaponRecordRsp> {
        let host = gacha_host(game, self.region).ok_or(Error::UnsupportedRegion)?;
        let mut params = vec![("token", token), ("server_id", server_id), ("pool_id", pool_id), ("lang", self.language.as_str())];
        if !seq_id.is_empty() {
            params.push(("seq_id", seq_id));
        }
        let url = format!("{}{}{}", host, GACHA_WEAPON_RECORD, crate::util::query(&params));
        Ok(self.http.client.get(url).send().await?.json().await?)
    }
}

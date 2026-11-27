use super::*;
use crate::{Error, Region, Result};

impl Session {
    pub async fn get_config(&self) -> Result<GetConfigRsp> {
        if self.region != Region::Global {
            return Err(Error::UnsupportedRegion);
        }
        let url = format!("{}{}", hosts(self.region).passport, GET_CONFIG);
        Ok(rpc(self, self.http.client.post(url), None).json(&serde_json::json!({})).send().await?.json().await?)
    }

    pub async fn get_switch_status(&self) -> Result<GetSwitchStatusRsp> {
        if self.region != Region::Global {
            return Err(Error::UnsupportedRegion);
        }
        let q = crate::util::query(&[("app_id", self.app_id.as_str()), ("platform", CLIENT_TYPE)]);
        let url = format!("{}{}{q}", hosts(self.region).passport_static, GET_SWITCH_STATUS);
        Ok(rpc(self, self.http.client.get(url), None).send().await?.json().await?)
    }

    pub async fn resolve_region(&mut self) -> Result<GetConfigRsp> {
        if self.region != Region::Global {
            return Ok(GetConfigRsp::default());
        }
        let cfg = self.get_config().await?;
        self.passport_base = Some(region_host(&cfg.data.ip.country_code).to_string());
        Ok(cfg)
    }

    pub async fn get_ext_list(&self) -> Result<GetExtListRsp> {
        let q = crate::util::query(&[("platform", DEVICE_FP_PLATFORM)]);
        let url = format!("{}{}{q}", hosts(self.region).device_fp, device_fp::GET_EXT_LIST);
        Ok(self.http.client.get(url).send().await?.json().await?)
    }

    pub async fn get_fp(&mut self, oaid: &str, device_board: &str) -> Result<GetFpRsp> {
        let (seed_id, seed_time, seed_fp, client_id) =
            (crate::util::gen_id(), crate::util::now_ms().to_string(), crate::util::rand_hex(13), crate::util::gen_id());
        let cn = self.region == Region::China;
        let oaid_key = if cn { "oaid" } else { "adid" };
        let body = GetFpReq {
            device_id: &self.device_id,
            seed_id: &seed_id,
            seed_time: &seed_time,
            platform: DEVICE_FP_PLATFORM,
            app_name: if cn { FP_APP_NAME_CN } else { FP_APP_NAME_OS },
            device_fp: &seed_fp,
            ext_fields: serde_json::json!({ oaid_key: oaid, "board": device_board }).to_string(),
            hoyolab_device_id: if cn { "" } else { &client_id },
            bbs_device_id: if cn { &client_id } else { "" },
        };
        let url = format!("{}{}", hosts(self.region).device_fp, device_fp::GET_FP);
        let rsp: GetFpRsp = self.http.client.post(url).json(&body).send().await?.json().await?;
        if !rsp.data.device_fp.is_empty() {
            self.device_fp = rsp.data.device_fp.clone();
        }
        Ok(rsp)
    }
}

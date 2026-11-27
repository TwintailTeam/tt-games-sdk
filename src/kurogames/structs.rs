use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};

pub(crate) fn null_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

pub(crate) fn de_string<'de, D>(d: D) -> Result<String, D::Error>
where D: Deserializer<'de> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum V {
        Str(String),
        Int(i64),
        Float(f64),
    }
    Ok(Option::<V>::deserialize(d)?
        .map(|v| match v {
            V::Str(s) => s,
            V::Int(n) => n.to_string(),
            V::Float(f) => f.to_string(),
        })
        .unwrap_or_default())
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct EmailLoginRsp {
    pub codes: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub id: String,
    #[serde(deserialize_with = "null_default")]
    pub cuid: String,
    #[serde(deserialize_with = "null_default")]
    pub email: String,
    #[serde(deserialize_with = "null_default")]
    pub username: String,
    #[serde(deserialize_with = "null_default")]
    pub sdkuserid: String,
    #[serde(deserialize_with = "null_default")]
    pub code: String,
    #[serde(rename = "firstLgn", deserialize_with = "null_default")]
    pub first_lgn: bool,
    #[serde(rename = "realNameKey", deserialize_with = "null_default")]
    pub real_name_key: String,
    #[serde(rename = "realNameUrl", deserialize_with = "null_default")]
    pub real_name_url: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SendEmailCodeRsp {
    pub codes: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SmsCodeRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    pub success: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SdkLoginCnData {
    #[serde(deserialize_with = "null_default")]
    pub token: String,
    #[serde(rename = "userId", deserialize_with = "de_string")]
    pub user_id: String,
    #[serde(deserialize_with = "null_default")]
    pub username: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SdkLoginCnRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    pub success: bool,
    #[serde(deserialize_with = "null_default")]
    pub data: SdkLoginCnData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct DefaultRoleData {
    #[serde(rename = "roleId", deserialize_with = "de_string")]
    pub role_id: String,
    #[serde(rename = "serverId", deserialize_with = "null_default")]
    pub server_id: String,
    #[serde(rename = "serverName", deserialize_with = "null_default")]
    pub server_name: String,
    #[serde(rename = "roleName", deserialize_with = "null_default")]
    pub role_name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct DefaultRoleRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    pub success: bool,
    #[serde(deserialize_with = "null_default")]
    pub data: DefaultRoleData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetTokenRsp {
    pub codes: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub access_token: String,
    #[serde(deserialize_with = "null_default")]
    pub level: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AutoLoginRsp {
    pub codes: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    #[serde(rename = "autoToken", deserialize_with = "null_default")]
    pub auto_token: String,
    #[serde(deserialize_with = "null_default")]
    pub code: String,
    #[serde(deserialize_with = "null_default")]
    pub id: String,
    #[serde(deserialize_with = "null_default")]
    pub cuid: String,
    #[serde(deserialize_with = "null_default")]
    pub username: String,
    #[serde(deserialize_with = "null_default")]
    pub sdkuserid: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct OauthCodeRsp {
    pub codes: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    #[serde(rename = "oauthCode", deserialize_with = "null_default")]
    pub oauth_code: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryPlayerInfoReq<'a> {
    pub oauth_code: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryRoleReq<'a> {
    pub oauth_code: &'a str,
    pub player_id: i64,
    pub region: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct LauncherRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: BTreeMap<String, String>,
}

#[derive(Serialize)]
pub struct GetUserDataReq<'a> {
    pub puid: &'a str,
    #[serde(rename = "cUid")]
    pub c_uid: &'a str,
    #[serde(rename = "cName")]
    pub c_name: &'a str,
    #[serde(rename = "accessToken")]
    pub access_token: &'a str,
}

#[derive(Serialize)]
pub struct GetServerUserDataReq<'a> {
    pub server: u32,
    pub puid: &'a str,
    #[serde(rename = "cUid")]
    pub c_uid: &'a str,
}

#[derive(Serialize)]
pub struct BindGameRoleReq<'a> {
    pub puid: &'a str,
    pub game_user_id: &'a str,
    pub game_username: &'a str,
    pub game_user_account: &'a str,
    pub game_role_id: &'a str,
    pub game_role_username: &'a str,
    pub game_role_level: &'a str,
    pub server: u32,
    #[serde(rename = "cUid")]
    pub c_uid: &'a str,
}

#[derive(Serialize)]
pub struct GetDiscordDataReq<'a> {
    pub code: &'a str,
    pub redirect_url: &'a str,
}

#[derive(Serialize)]
pub struct BindReq<'a> {
    pub discord_user_id: &'a str,
    pub discord_username: &'a str,
    pub discord_avatar: &'a str,
    pub discord_id: &'a str,
    pub puid: &'a str,
}

#[derive(Serialize)]
pub struct UntieReq<'a> {
    pub discord_user_id: &'a str,
    pub puid: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ConfigData {
    #[serde(deserialize_with = "null_default")]
    pub image: String,
    #[serde(deserialize_with = "null_default")]
    pub user_image: String,
    #[serde(deserialize_with = "null_default")]
    pub status: i64,
    #[serde(deserialize_with = "de_string")]
    pub start_time: String,
    #[serde(deserialize_with = "de_string")]
    pub end_time: String,
    #[serde(deserialize_with = "de_string")]
    pub timestamp: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BindInfo {
    #[serde(deserialize_with = "null_default")]
    pub token: String,
    #[serde(deserialize_with = "de_string")]
    pub game_role_id: String,
    #[serde(deserialize_with = "null_default")]
    pub discord_user_id: String,
    #[serde(deserialize_with = "null_default")]
    pub discord_username: String,
    #[serde(deserialize_with = "null_default")]
    pub discord_avatar: String,
    #[serde(deserialize_with = "null_default")]
    pub status: i64,
    #[serde(deserialize_with = "null_default")]
    pub server: i64,
    #[serde(deserialize_with = "de_string")]
    pub selected_role_id: String,
    #[serde(deserialize_with = "null_default")]
    pub not_replaced: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ServerRole {
    #[serde(deserialize_with = "de_string")]
    pub game_role_id: String,
    #[serde(deserialize_with = "null_default")]
    pub game_role_username: String,
    #[serde(deserialize_with = "de_string")]
    pub game_role_level: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct DiscordInfo {
    #[serde(deserialize_with = "null_default")]
    pub discord_user_id: String,
    #[serde(deserialize_with = "null_default")]
    pub discord_username: String,
    #[serde(deserialize_with = "null_default")]
    pub discord_avatar: String,
    #[serde(deserialize_with = "null_default")]
    pub discord_id: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct ConfigRsp {
    pub code: i64,
    #[serde(default, deserialize_with = "null_default")]
    pub message: String,
    #[serde(default, deserialize_with = "null_default")]
    pub request_id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub data: ConfigData,
}

#[derive(Debug, Default, Deserialize)]
pub struct UserDataRsp {
    pub code: i64,
    #[serde(default, deserialize_with = "null_default")]
    pub message: String,
    #[serde(default, deserialize_with = "null_default")]
    pub request_id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub data: BindInfo,
}

#[derive(Debug, Default, Deserialize)]
pub struct ServerUserDataRsp {
    pub code: i64,
    #[serde(default, deserialize_with = "null_default")]
    pub message: String,
    #[serde(default, deserialize_with = "null_default")]
    pub request_id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub data: ServerRole,
}

#[derive(Debug, Default, Deserialize)]
pub struct DiscordDataRsp {
    pub code: i64,
    #[serde(default, deserialize_with = "null_default")]
    pub message: String,
    #[serde(default, deserialize_with = "null_default")]
    pub request_id: String,
    #[serde(default, deserialize_with = "null_default")]
    pub data: DiscordInfo,
}

#[derive(Debug, Default, Deserialize)]
pub struct LinkStatusRsp {
    pub code: i64,
    #[serde(default, deserialize_with = "null_default")]
    pub message: String,
    #[serde(default, deserialize_with = "null_default")]
    pub request_id: String,
}

#[derive(Serialize)]
pub struct PgrLoginReq<'a> {
    pub cuid: &'a str,
    pub puid: &'a str,
    #[serde(rename = "userId")]
    pub user_id: &'a str,
    pub cname: &'a str,
    #[serde(rename = "accessToken")]
    pub access_token: &'a str,
    pub server: u32,
    pub source: &'a str,
}

#[derive(Serialize)]
pub struct PgrDiscordDataReq<'a> {
    pub code: &'a str,
    pub app_id: &'a str,
    pub is_text: bool,
}

#[derive(Serialize)]
pub struct PgrBindReq<'a> {
    pub discord_user_id: &'a str,
    pub discord_username: &'a str,
    pub discord_avatar: &'a str,
    pub puid: &'a str,
}

#[derive(Serialize)]
pub struct PgrUntieReq<'a> {
    pub discord_user_id: &'a str,
    pub puid: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PgrServer {
    #[serde(deserialize_with = "null_default")]
    pub id: i64,
    #[serde(deserialize_with = "null_default")]
    pub lang: String,
    #[serde(deserialize_with = "null_default")]
    pub name: String,
    #[serde(deserialize_with = "de_string")]
    pub app_id: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PgrConfigData {
    #[serde(deserialize_with = "null_default")]
    pub server: Vec<PgrServer>,
    #[serde(deserialize_with = "de_string")]
    pub now_time: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PgrConfigRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub request_id: String,
    #[serde(deserialize_with = "null_default")]
    pub data: PgrConfigData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PgrLoginRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub request_id: String,
    #[serde(deserialize_with = "de_string")]
    pub data: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PgrDiscordInfo {
    #[serde(deserialize_with = "null_default")]
    pub discord_user_id: String,
    #[serde(deserialize_with = "null_default")]
    pub discord_username: String,
    #[serde(deserialize_with = "null_default")]
    pub discord_avatar: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PgrUserInfoRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub request_id: String,
    #[serde(deserialize_with = "null_default")]
    pub data: PgrDiscordInfo,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PgrDiscordDataRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub request_id: String,
    #[serde(deserialize_with = "null_default")]
    pub data: PgrDiscordInfo,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PgrLinkStatusRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub request_id: String,
}

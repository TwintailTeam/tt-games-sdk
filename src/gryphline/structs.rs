use serde::{Deserialize, Deserializer, Serialize};

pub(crate) fn null_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Default + Deserialize<'de>,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

#[derive(Serialize)]
pub struct GeeTestValidate<'a> {
    pub lot_number: &'a str,
    pub captcha_output: &'a str,
    pub pass_token: &'a str,
    pub gen_time: &'a str,
    pub challenge: &'a str,
}

impl<'a> GeeTestValidate<'a> {
    pub(crate) fn from_captcha(captcha: &'a crate::Captcha) -> Option<GeeTestValidate<'a>> {
        match captcha {
            crate::Captcha::GeeTest { lot_number, captcha_output, pass_token, gen_time, challenge } => {
                Some(GeeTestValidate { lot_number, captcha_output, pass_token, gen_time, challenge })
            }
            _ => None,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenByEmailPasswordReq<'a> {
    pub email: &'a str,
    pub password: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha: Option<GeeTestValidate<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenByPhonePasswordReq<'a> {
    pub phone: &'a str,
    pub password: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha: Option<GeeTestValidate<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenByThirdPartyTokenReq<'a> {
    pub channel_id: i64,
    pub channel_token: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha: Option<GeeTestValidate<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SendEmailCodeReq<'a> {
    pub email: &'a str,
    pub r#type: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha: Option<GeeTestValidate<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct U8TokenByChannelTokenReq<'a> {
    pub app_id: &'a str,
    pub channel_master_id: &'a str,
    pub channel_token: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha: Option<GeeTestValidate<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct U8GrantReq<'a> {
    pub token: &'a str,
    pub r#type: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha: Option<GeeTestValidate<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CookieStoreReq<'a> {
    pub content: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenByExchangeCodeReq<'a> {
    pub code: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExchangeCodeByTokenReq<'a> {
    pub token: &'a str,
    pub source: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelTokenByCodeReq<'a> {
    pub code: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisterReq<'a> {
    pub email: &'a str,
    pub password: &'a str,
    pub code: &'a str,
    pub email_subscription: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha: Option<GeeTestValidate<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ForgetPasswordReq<'a> {
    pub email: &'a str,
    pub password: &'a str,
    pub code: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub captcha: Option<GeeTestValidate<'a>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogoutReq<'a> {
    pub token: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantReq<'a> {
    pub token: &'a str,
    pub app_code: &'a str,
    pub r#type: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OauthAppReq<'a> {
    pub token: &'a str,
    pub app_code: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenByUidReq<'a> {
    pub token: &'a str,
    pub uid: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SetDefaultRoleReq<'a> {
    pub token: &'a str,
    pub app_code: &'a str,
    pub channel_master_id: i64,
    pub uid: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    pub role_id: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenData {
    pub token: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GameRole {
    #[serde(deserialize_with = "null_default")]
    pub role_id: String,
    #[serde(deserialize_with = "null_default")]
    pub nick_name: String,
    #[serde(deserialize_with = "null_default")]
    pub level: i64,
    #[serde(deserialize_with = "null_default")]
    pub server_id: String,
    #[serde(deserialize_with = "null_default")]
    pub server_name: String,
    #[serde(deserialize_with = "null_default")]
    pub is_default: bool,
    #[serde(deserialize_with = "null_default")]
    pub is_banned: bool,
    #[serde(deserialize_with = "null_default")]
    pub register_ts: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BindingAccount {
    #[serde(deserialize_with = "null_default")]
    pub uid: String,
    #[serde(deserialize_with = "null_default")]
    pub channel_master_id: i64,
    #[serde(deserialize_with = "null_default")]
    pub channel_name: String,
    #[serde(deserialize_with = "null_default")]
    pub is_official: bool,
    #[serde(deserialize_with = "null_default")]
    pub is_default: bool,
    #[serde(deserialize_with = "null_default")]
    pub is_deleted: bool,
    #[serde(deserialize_with = "null_default")]
    pub is_banned: bool,
    #[serde(deserialize_with = "null_default")]
    pub register_ts: i64,
    #[serde(deserialize_with = "null_default")]
    pub roles: Vec<GameRole>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GameAppInfo {
    #[serde(deserialize_with = "null_default")]
    pub app_code: String,
    #[serde(deserialize_with = "null_default")]
    pub app_name: String,
    #[serde(deserialize_with = "null_default")]
    pub support_multi_server: bool,
    #[serde(deserialize_with = "null_default")]
    pub binding_list: Vec<BindingAccount>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BindingListData {
    #[serde(deserialize_with = "null_default")]
    pub list: Vec<GameAppInfo>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserBasic {
    pub hg_id: String,
    pub email: String,
    pub nick_name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenRsp {
    pub status: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub data: TokenData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ExchangeCodeData {
    #[serde(deserialize_with = "null_default")]
    pub code: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExchangeCodeRsp {
    pub status: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub data: ExchangeCodeData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChannelTokenData {
    #[serde(deserialize_with = "null_default")]
    pub channel_id: i64,
    #[serde(deserialize_with = "null_default")]
    pub channel_token: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelTokenRsp {
    pub status: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub data: ChannelTokenData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BindingListRsp {
    pub status: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub data: BindingListData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserBasicRsp {
    pub status: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub data: UserBasic,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatusRsp {
    pub status: i64,
    pub msg: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActCommon<'a> {
    pub app_code: &'a str,
    pub channel: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActLoginReq<'a> {
    pub app_code: &'a str,
    pub channel: &'a str,
    pub u8_token: &'a str,
    pub server_id: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActBindReq<'a> {
    pub app_code: &'a str,
    pub channel: &'a str,
    pub open_id: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ActPlatRole {
    #[serde(deserialize_with = "null_default")]
    pub uid: String,
    #[serde(deserialize_with = "null_default")]
    pub role_id: String,
    #[serde(deserialize_with = "null_default")]
    pub server_id: String,
    #[serde(deserialize_with = "null_default")]
    pub server_name: String,
    #[serde(deserialize_with = "null_default")]
    pub nick_name: String,
    #[serde(deserialize_with = "null_default")]
    pub level: i64,
    #[serde(deserialize_with = "null_default")]
    pub channel_master_id: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChannelInfo {
    pub channel_user_name: String,
    pub channel_user_id: String,
    pub open_id: String,
    pub avatar: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PendingOAuth {
    pub open_id: String,
    pub channel_user_name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ThemeData {
    #[serde(deserialize_with = "null_default")]
    pub id: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BindingInfo {
    #[serde(deserialize_with = "null_default")]
    pub plat_role_info: ActPlatRole,
    pub channel_info: Option<ChannelInfo>,
    pub pending_o_auth: Option<PendingOAuth>,
    pub claim_reward_at: Option<i64>,
    pub auth_level: Option<i64>,
    pub theme_data: Option<ThemeData>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthorizeData {
    pub auth_url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActThemeReq<'a> {
    pub app_code: &'a str,
    pub channel: &'a str,
    pub theme_id: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BindingInfoRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub reason: String,
    #[serde(deserialize_with = "null_default")]
    pub data: BindingInfo,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AuthorizeRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub reason: String,
    #[serde(deserialize_with = "null_default")]
    pub data: AuthorizeData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ActStatusRsp {
    pub code: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub reason: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CookieStoreData {
    #[serde(deserialize_with = "null_default")]
    pub content: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CookieStoreRsp {
    pub code: i64,
    pub status_code: i64,
    #[serde(deserialize_with = "null_default")]
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CookieStoreData,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateCredReq<'a> {
    pub kind: i64,
    pub code: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GrantData {
    #[serde(deserialize_with = "null_default")]
    pub code: String,
    #[serde(deserialize_with = "null_default")]
    pub token: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantRsp {
    pub status: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GrantData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct GrantInfoData {
    #[serde(deserialize_with = "null_default")]
    pub uid: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantInfoRsp {
    pub status: i64,
    #[serde(default, deserialize_with = "null_default")]
    pub msg: String,
    #[serde(default, deserialize_with = "null_default")]
    pub title: String,
    #[serde(rename = "type", default, deserialize_with = "null_default")]
    pub r#type: String,
    #[serde(default)]
    pub data: GrantInfoData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CredData {
    #[serde(deserialize_with = "null_default")]
    pub cred: String,
    #[serde(deserialize_with = "null_default")]
    pub user_id: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CredRsp {
    pub code: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CredData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CharRecord {
    #[serde(deserialize_with = "null_default")]
    pub char_id: String,
    #[serde(deserialize_with = "null_default")]
    pub char_name: String,
    #[serde(deserialize_with = "null_default")]
    pub gacha_ts: String,
    #[serde(deserialize_with = "null_default")]
    pub kind: String,
    #[serde(deserialize_with = "null_default")]
    pub is_free: bool,
    #[serde(deserialize_with = "null_default")]
    pub is_new: bool,
    #[serde(deserialize_with = "null_default")]
    pub pool_id: String,
    #[serde(deserialize_with = "null_default")]
    pub pool_name: String,
    #[serde(deserialize_with = "null_default")]
    pub rarity: i64,
    #[serde(deserialize_with = "null_default")]
    pub seq_id: String,
    pub pool_version: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WeaponRecord {
    #[serde(deserialize_with = "null_default")]
    pub pool_id: String,
    #[serde(deserialize_with = "null_default")]
    pub pool_name: String,
    #[serde(deserialize_with = "null_default")]
    pub weapon_id: String,
    #[serde(deserialize_with = "null_default")]
    pub weapon_name: String,
    #[serde(deserialize_with = "null_default")]
    pub weapon_type: String,
    #[serde(deserialize_with = "null_default")]
    pub rarity: i64,
    #[serde(deserialize_with = "null_default")]
    pub is_new: bool,
    #[serde(deserialize_with = "null_default")]
    pub gacha_ts: String,
    #[serde(deserialize_with = "null_default")]
    pub seq_id: String,
    #[serde(deserialize_with = "null_default")]
    pub kind: String,
    pub pool_version: Option<i64>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WeaponPool {
    #[serde(deserialize_with = "null_default")]
    pub pool_id: String,
    #[serde(deserialize_with = "null_default")]
    pub pool_name: String,
    #[serde(deserialize_with = "null_default")]
    pub pool_type: String,
    #[serde(deserialize_with = "null_default")]
    pub online: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CharMetaTab {
    #[serde(deserialize_with = "null_default")]
    pub pool_name: String,
    #[serde(deserialize_with = "null_default")]
    pub pool_id: String,
    #[serde(deserialize_with = "null_default")]
    pub pool_type: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CharMetaData {
    #[serde(deserialize_with = "null_default")]
    pub tabs: Vec<CharMetaTab>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CharRecordData {
    #[serde(deserialize_with = "null_default")]
    pub list: Vec<CharRecord>,
    #[serde(deserialize_with = "null_default")]
    pub has_more: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WeaponRecordData {
    #[serde(deserialize_with = "null_default")]
    pub list: Vec<WeaponRecord>,
    #[serde(deserialize_with = "null_default")]
    pub has_more: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharRecordRsp {
    pub code: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CharRecordData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharMetaRsp {
    pub code: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CharMetaData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponRecordRsp {
    pub code: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub data: WeaponRecordData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeaponPoolRsp {
    pub code: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub data: Vec<WeaponPool>,
}

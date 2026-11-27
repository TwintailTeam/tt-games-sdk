use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

fn null_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Scalar {
    Str(String),
    Int(i64),
    Float(f64),
    Bool(bool),
}

fn flex_string<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    Ok(match Option::<Scalar>::deserialize(deserializer)? {
        Some(Scalar::Str(s)) => s,
        Some(Scalar::Int(i)) => i.to_string(),
        Some(Scalar::Float(f)) => f.to_string(),
        Some(Scalar::Bool(b)) => b.to_string(),
        None => String::new(),
    })
}

fn flex_i64<'de, D: serde::Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    Ok(match Option::<Scalar>::deserialize(deserializer)? {
        Some(Scalar::Int(i)) => i,
        Some(Scalar::Float(f)) => f as i64,
        Some(Scalar::Str(s)) => s.parse().unwrap_or_default(),
        Some(Scalar::Bool(b)) => i64::from(b),
        None => 0,
    })
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct UserInfo {
    #[serde(deserialize_with = "flex_string")]
    pub aid: String,
    #[serde(deserialize_with = "flex_string")]
    pub mid: String,
    #[serde(deserialize_with = "flex_string")]
    pub account_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub email: String,
    #[serde(deserialize_with = "flex_string")]
    pub area_code: String,
    #[serde(deserialize_with = "flex_string")]
    pub mobile: String,
    #[serde(deserialize_with = "flex_string")]
    pub safe_mobile: String,
    #[serde(deserialize_with = "flex_string")]
    pub realname: String,
    #[serde(deserialize_with = "flex_string")]
    pub identity_code: String,
    #[serde(deserialize_with = "flex_string")]
    pub is_email_verify: String,
    #[serde(deserialize_with = "flex_string")]
    pub unmasked_email: String,
    #[serde(deserialize_with = "flex_i64")]
    pub unmasked_email_type: i64,
    #[serde(deserialize_with = "flex_string")]
    pub country: String,
    #[serde(deserialize_with = "flex_string")]
    pub safe_area_code: String,
    #[serde(deserialize_with = "flex_string")]
    pub rebind_area_code: String,
    #[serde(deserialize_with = "flex_string")]
    pub rebind_mobile: String,
    #[serde(deserialize_with = "flex_string")]
    pub rebind_mobile_time: String,
    #[serde(deserialize_with = "flex_string")]
    pub password_time: String,
    #[serde(deserialize_with = "flex_i64")]
    pub is_adult: i64,
    #[serde(deserialize_with = "null_default")]
    pub links: Vec<AccountLink>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AccountLink {
    pub thirdparty: String,
    pub union_id: String,
    pub nickname: String,
    #[serde(deserialize_with = "flex_string")]
    pub email: String,
    #[serde(rename = "subType", deserialize_with = "flex_string")]
    pub sub_type: String,
    #[serde(deserialize_with = "flex_string")]
    pub sub_union_id: String,
    #[serde(deserialize_with = "flex_string")]
    pub access_token: String,
    #[serde(deserialize_with = "flex_string")]
    pub refresh_token: String,
    #[serde(deserialize_with = "flex_string")]
    pub scope: String,
    #[serde(deserialize_with = "flex_i64")]
    pub token_expire_at: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Token {
    #[serde(deserialize_with = "flex_i64")]
    pub token_type: i64,
    #[serde(deserialize_with = "flex_string")]
    pub token: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct NamedToken {
    pub name: String,
    pub token: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct IpInfo {
    pub country_code: String,
    pub area_code: String,
    pub language: String,
    pub timezone: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct LoginData {
    #[serde(deserialize_with = "null_default")]
    pub user_info: UserInfo,
    #[serde(deserialize_with = "null_default")]
    pub account_info: UserInfo,
    #[serde(deserialize_with = "null_default")]
    pub token: Token,
    #[serde(deserialize_with = "null_default")]
    pub stoken: String,
    #[serde(alias = "list", deserialize_with = "null_default")]
    pub token_list: Vec<Token>,
}

#[derive(Serialize)]
pub struct AppLoginByAuthTicketReq<'a> {
    pub ticket: &'a str,
}

#[derive(Serialize)]
pub struct AppLoginByPasswordReq {
    pub account: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct WebLoginByPasswordReq {
    pub account: String,
    pub password: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_type: Option<i64>,
}

#[derive(Serialize)]
pub struct AppLoginByThirdPartyReq<'a> {
    pub thirdparty_type: &'a str,
    pub token: &'a str,
}

#[derive(Serialize)]
pub struct RegisterByEmailReq<'a> {
    pub action_ticket: &'a str,
    pub email: String,
    pub password: String,
    pub token_type: i64,
    pub marketing_status: i64,
}

#[derive(Serialize)]
pub struct ReactivateAccountReq<'a> {
    pub action_ticket: &'a str,
}

#[derive(Serialize)]
pub struct GetSTokenByGameTokenReq<'a> {
    pub account_id: i64,
    pub game_token: &'a str,
}

#[derive(Serialize)]
pub struct GetTokenByGameTokenReq<'a> {
    pub game_token: &'a str,
}

#[derive(Serialize)]
pub struct GetTokenBySTokenReq<'a> {
    pub mid: &'a str,
    pub stoken: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetConfigData {
    pub ip: IpInfo,
    pub tick_marketing_email: bool,
    #[serde(deserialize_with = "null_default")]
    pub area_wl: Vec<String>,
    pub age_gate_enabled: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct SwitchFlag {
    pub enabled: bool,
    pub disabled_versions: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetSwitchStatusData {
    pub switch_status_map: BTreeMap<String, SwitchFlag>,
}

#[derive(Serialize)]
pub struct VerifySTokenReq<'a> {
    pub mid: &'a str,
    pub stoken: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct TokenVerification {
    pub user_info: UserInfo,
    #[serde(deserialize_with = "null_default")]
    pub tokens: Vec<Token>,
    pub ext_user_info: ExtUserInfo,
    #[serde(rename = "AgeGroup", deserialize_with = "flex_i64")]
    pub age_group: i64,
    #[serde(deserialize_with = "flex_string")]
    pub birthday_format: String,
    #[serde(deserialize_with = "flex_string")]
    pub masked_parent_email: String,
    #[serde(deserialize_with = "flex_i64")]
    pub allow_change_email: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ExtUserInfo {
    #[serde(deserialize_with = "flex_string")]
    pub guardian_email: String,
    #[serde(deserialize_with = "flex_string")]
    pub birth: String,
}

#[derive(Serialize)]
pub struct LogoutReq<'a> {
    pub mid: &'a str,
    pub token: LogoutToken<'a>,
}

#[derive(Serialize)]
pub struct LogoutToken<'a> {
    pub token: &'a str,
    pub token_type: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct LogoutData {
    pub is_succ: bool,
}

#[derive(Serialize)]
pub struct GetCrossTokenUrlBySTokenReq<'a> {
    pub mid: &'a str,
    pub stoken: &'a str,
    pub dest: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetCrossTokenUrlBySTokenData {
    pub url: String,
}

#[derive(Serialize)]
pub struct CreateActionTicketReq<'a> {
    pub action_type: &'a str,
    pub account: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateActionTicketData {
    pub risk_ticket: String,
    pub verify_str: String,
    pub action_ticket: String,
    pub user_info: UserInfo,
    pub verify_method_combinations: Vec<VerifyMethodCombination>,
}

impl CreateActionTicketData {
    pub fn strategy(&self) -> Option<VerifyStrategy> { serde_json::from_str(&self.verify_str).ok() }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum VerifyMethodCombination {
    One(i64),
    Many(Vec<i64>),
}

impl Default for VerifyMethodCombination {
    fn default() -> Self { VerifyMethodCombination::Many(Vec::new()) }
}

impl VerifyMethodCombination {
    pub fn methods(&self) -> Vec<i64> {
        match self {
            VerifyMethodCombination::One(method) => vec![*method],
            VerifyMethodCombination::Many(methods) => methods.clone(),
        }
    }

    pub fn contains(&self, method: super::VerifyMethod) -> bool { self.methods().contains(&(method as i64)) }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ActionTicketVerifyInfo {
    pub status: String,
    pub verify_method_combinations: Vec<VerifyMethodCombination>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetActionTicketInfoData {
    pub verify_info: ActionTicketVerifyInfo,
}

#[derive(Serialize)]
pub struct GetActionTicketInfoReq<'a> {
    pub action_type: &'a str,
    pub action_ticket: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct VerifyStrategy {
    pub ticket: String,
    pub verify_type: String,
}

#[derive(Serialize)]
pub struct VerifyActionTicketReq<'a> {
    pub action_type: &'a str,
    pub action_ticket: &'a str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub email: String,
    #[serde(skip_serializing_if = "str_is_empty")]
    pub email_captcha: &'a str,
    #[serde(skip_serializing_if = "str_is_empty")]
    pub mobile_captcha: &'a str,
    pub verify_method_combination: &'a VerifyMethodCombination,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct VerifyActionTicketData {
    pub ticket: String,
    pub is_verified: bool,
}

#[derive(Serialize)]
pub struct CreateEmailCaptchaByActionTicketReq<'a> {
    pub action_type: &'a str,
    pub action_ticket: &'a str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub email: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateEmailCaptchaByActionTicketData {
    pub action_ticket: String,
}

#[derive(Serialize)]
pub struct CreateAuthTicketBySTokenReq<'a> {
    pub mid: &'a str,
    pub stoken: &'a str,
    pub biz_name: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateAuthTicketBySTokenData {
    pub ticket: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AgeGateLoadTicketData {
    pub ticket: String,
    pub age_gate_status: String,
}

#[derive(Serialize)]
pub struct CreateBySmartCaptchaTicketReq<'a> {
    pub ticket: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateBySmartCaptchaTicketData {
    pub mmt_type: i64,
    #[serde(deserialize_with = "null_default")]
    pub data: String,
}

impl CreateBySmartCaptchaTicketData {
    pub fn geetest(&self) -> Option<Mmt> { serde_json::from_str(&self.data).ok() }
}

#[derive(Serialize)]
pub struct CheckSmartCaptchaReq<'a> {
    pub ticket: &'a str,
    pub check_data: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CheckSmartCaptchaData {}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CookieAccountInfo {
    pub cookie_token: String,
    pub uid: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetLTokenBySTokenData {
    pub ltoken: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetActionTicketBySTokenData {
    pub ticket: String,
    pub is_verified: bool,
    pub account_info: AccountProfile,
}

#[derive(Serialize)]
pub struct GetActionTicketBySTokenReq<'a> {
    pub mid: &'a str,
    pub stoken: &'a str,
    pub action_type: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetMultiTokenByLoginTicketData {
    pub list: Vec<NamedToken>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AccountProfile {
    #[serde(deserialize_with = "flex_string")]
    pub account_id: String,
    #[serde(deserialize_with = "flex_string")]
    pub account_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub nick_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub email: String,
    #[serde(deserialize_with = "flex_string")]
    pub mobile: String,
    #[serde(deserialize_with = "flex_string")]
    pub area_code: String,
    #[serde(deserialize_with = "flex_string")]
    pub country: String,
    #[serde(deserialize_with = "flex_i64")]
    pub gender: i64,
    #[serde(deserialize_with = "flex_i64")]
    pub user_icon_id: i64,
    #[serde(deserialize_with = "flex_string")]
    pub apple_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub cx_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub facebook_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub game_center_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub google_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub sony_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub steam_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub twitter_name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Role {
    pub game_uid: String,
    pub nickname: String,
    pub region: String,
    pub region_name: String,
    pub level: i64,
    pub is_chosen: bool,
    pub is_official: bool,
    pub game_biz: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct IsMobileRegistrableData {
    pub status: i64,
    pub is_registable: i64,
}

impl IsMobileRegistrableData {
    pub fn is_registered(&self) -> bool { self.status != self.is_registable }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ServerRegion {
    pub name: String,
    pub region: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AllRegions {
    pub list: Vec<ServerRegion>,
}

#[derive(Serialize)]
pub struct BindThirdPartyReq<'a> {
    pub action_ticket: &'a str,
    pub thirdparty_type: &'a str,
    #[serde(skip_serializing_if = "str_is_empty")]
    pub token: &'a str,
}

#[derive(Serialize)]
pub struct UnbindMobileReq<'a> {
    pub action_ticket: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ThirdPartyBindingData {
    pub thirdparty: String,
    pub nickname: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GameRoles {
    pub list: Vec<Role>,
}

#[derive(Serialize)]
pub struct GenAuthKeyReq<'a> {
    pub game_uid: &'a str,
    pub region: &'a str,
    pub game_biz: &'a str,
    pub auth_appid: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AuthKey {
    pub authkey: String,
    pub authkey_ver: i64,
    pub sign_type: i64,
}

impl AuthKey {
    pub fn decoded(&self) -> String { crate::util::pct_decode(&self.authkey) }
}

#[derive(Serialize)]
pub struct GetFpReq<'a> {
    pub device_id: &'a str,
    pub seed_id: &'a str,
    pub seed_time: &'a str,
    pub platform: &'a str,
    pub app_name: &'a str,
    pub device_fp: &'a str,
    pub ext_fields: String,
    #[serde(skip_serializing_if = "str_is_empty")]
    pub hoyolab_device_id: &'a str,
    #[serde(skip_serializing_if = "str_is_empty")]
    pub bbs_device_id: &'a str,
}

fn str_is_empty(s: &&str) -> bool { s.is_empty() }

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetFpData {
    pub device_fp: String,
    pub code: i64,
    pub msg: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetExtListData {
    pub code: i64,
    pub msg: String,
    #[serde(deserialize_with = "null_default")]
    pub ext_list: Vec<String>,
}

#[derive(Serialize)]
pub struct QrcodeFetchReq<'a> {
    pub app_id: &'a str,
    pub device: &'a str,
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct QrcodeFetchData {
    pub url: String,
    pub ticket: String,
}

#[derive(Serialize)]
pub struct QrcodeQueryReq<'a> {
    pub app_id: &'a str,
    pub device: &'a str,
    pub ticket: &'a str,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum QrStat {
    Created,
    Scanned,
    Confirmed,
    #[default]
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct QrcodeQueryData {
    pub stat: QrStat,
    pub payload: QrPayload,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct QrPayload {
    pub proto: String,
    pub raw: String,
    pub ext: String,
}

impl QrPayload {
    pub fn account(&self) -> Option<QrAccount> { serde_json::from_str(&self.raw).ok() }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct QrAccount {
    pub uid: String,
    pub token: String,
}

impl QrAccount {
    pub fn account_id(&self) -> Option<i64> { self.uid.parse().ok() }
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct Mmt {
    pub new_captcha: i64,
    pub success: i64,
    pub challenge: String,
    pub gt: String,
    pub risk_type: String,
    pub use_v4: bool,
    pub session_id: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct AigisEmbedded {
    session_id: String,
    mmt_type: i64,
    data: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct AigisInline {
    session_id: String,
    mmt_type: i64,
    data: Mmt,
}

#[derive(Debug, Default, Clone)]
pub struct Aigis {
    pub session_id: String,
    pub mmt_type: i64,
    pub geetest: Mmt,
    pub raw: String,
}

impl Aigis {
    pub fn parse(raw: &str) -> Aigis {
        if let Ok(head) = serde_json::from_str::<AigisEmbedded>(raw) {
            let geetest = serde_json::from_str(&head.data).unwrap_or_default();
            return Aigis { session_id: head.session_id, mmt_type: head.mmt_type, geetest, raw: raw.to_string() };
        }
        if let Ok(head) = serde_json::from_str::<AigisInline>(raw) {
            return Aigis { session_id: head.session_id, mmt_type: head.mmt_type, geetest: head.data, raw: raw.to_string() };
        }
        let (session_id, b64) = raw.split_once(';').unwrap_or((raw, ""));
        let geetest = crate::util::base64_decode(b64).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        Aigis { session_id: session_id.to_string(), mmt_type: 0, geetest, raw: raw.to_string() }
    }
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct MmtResult {
    pub geetest_challenge: String,
    pub geetest_validate: String,
    pub geetest_seccode: String,
}

impl MmtResult {
    pub fn aigis_header(&self, session_id: &str) -> String {
        let json = serde_json::to_string(self).unwrap_or_default();
        super::aigis_header(session_id, &json)
    }

    pub fn check_data(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_default();
        crate::util::base64_encode(json.as_bytes())
    }
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct MmtV4Result {
    pub captcha_id: String,
    pub lot_number: String,
    pub pass_token: String,
    pub gen_time: String,
    pub captcha_output: String,
}

impl MmtV4Result {
    pub fn aigis_header(&self, session_id: &str) -> String {
        let json = serde_json::to_string(self).unwrap_or_default();
        super::aigis_header(session_id, &json)
    }
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(default)]
pub struct ActionTicket {
    pub risk_ticket: String,
    pub verify_str: String,
}

impl ActionTicket {
    pub fn strategy(&self) -> Option<VerifyStrategy> { serde_json::from_str(&self.verify_str).ok() }

    pub fn verify_header(&self) -> String {
        let strategy = self.verify_str.clone();
        serde_json::json!({ "risk_ticket": self.risk_ticket, "verify_str": strategy }).to_string()
    }
}

#[derive(Serialize)]
pub struct RiskyCheckReq<'a> {
    pub action_type: &'a str,
    pub api_name: &'a str,
    #[serde(skip_serializing_if = "str_is_empty")]
    pub username: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RiskyCheckData {
    pub id: String,
    pub action: String,
    pub geetest: Mmt,
}

impl RiskyCheckData {
    pub fn needs_geetest(&self) -> bool { self.action == "ACTION_GEETEST" }

    pub fn risky_header(&self) -> String { super::risky_header(&self.id, "", "") }

    pub fn risky_header_solved(&self, solved: &MmtResult) -> String { super::risky_header(&self.id, &solved.geetest_challenge, &solved.geetest_validate) }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Account {
    pub uid: String,
    pub name: String,
    pub email: String,
    pub mobile: String,
    pub is_email_verify: String,
    pub realname: String,
    pub identity_card: String,
    pub token: String,
    pub safe_mobile: String,
    pub facebook_name: String,
    pub google_name: String,
    pub twitter_name: String,
    pub game_center_name: String,
    pub apple_name: String,
    pub sony_name: String,
    pub tap_name: String,
    pub country: String,
    pub reactivate_ticket: String,
    pub area_code: String,
    pub device_grant_ticket: String,
    pub steam_name: String,
    pub unmasked_email: String,
    pub unmasked_email_type: i64,
    pub cx_name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ShieldLoginData {
    pub account: Account,
    pub device_grant_required: bool,
    #[serde(rename = "safe_moblie_required")]
    pub safe_mobile_required: bool,
    pub realperson_required: bool,
    pub reactivate_required: bool,
    pub realname_operation: String,
}

#[derive(Serialize)]
pub struct ShieldLoginReq<'a> {
    pub account: &'a str,
    pub password: String,
    pub is_crypto: bool,
}

#[derive(Serialize)]
pub struct PreGrantByTicketReq<'a> {
    pub way: &'a str,
    pub action_ticket: &'a str,
    pub device: GrantDevice<'a>,
}

#[derive(Serialize)]
pub struct GrantDevice<'a> {
    pub device_model: &'a str,
    pub device_id: &'a str,
    pub client: i64,
    pub device_name: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PreGrantByTicketData {
    pub is_verify: bool,
}

#[derive(Serialize)]
pub struct DeviceGrantReq<'a> {
    pub code: &'a str,
    pub ticket: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct DeviceGrantData {
    pub game_token: String,
    pub login_ticket: String,
}

#[derive(Serialize)]
pub struct GameLoginReq<'a> {
    pub channel_id: i64,
    pub device: &'a str,
    pub app_id: &'a str,
    #[serde(deserialize_with = "null_default")]
    pub data: String,
    pub sign: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GameLoginData {
    pub combo_id: String,
    pub open_id: String,
    pub combo_token: String,
    pub heartbeat: bool,
    pub account_type: i64,
}

#[derive(Serialize)]
pub struct CreateLoginCaptchaReq {
    pub mobile: String,
    pub area_code: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateLoginCaptchaData {
    pub action_type: String,
    pub captcha_length: i64,
}

#[derive(Serialize)]
pub struct LoginByMobileCaptchaReq<'a> {
    pub mobile: String,
    pub area_code: String,
    pub captcha: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateQRLoginData {
    pub url: String,
    pub ticket: String,
}

#[derive(Serialize)]
pub struct QueryQRLoginStatusReq<'a> {
    pub ticket: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct QueryQRLoginStatusData {
    pub status: String,
    pub user_info: UserInfo,
    pub tokens: Vec<NamedToken>,
}

#[derive(Serialize)]
pub struct VerifyActionTicketPartlyReq<'a> {
    pub action_type: &'a str,
    pub action_ticket: &'a str,
    pub email_captcha: &'a str,
    pub verify_method: i64,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct VerifyActionTicketPartlyData {
    pub is_verify: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ThirdPartyUser {
    pub open_id: String,
    pub avatar: String,
    pub display_name: String,
    #[serde(deserialize_with = "flex_string")]
    pub platform: String,
    #[serde(deserialize_with = "flex_i64")]
    pub unbind_count: i64,
    pub unbind_limit: i64,
}

#[derive(Serialize)]
pub struct BadgeLoginAccountReq<'a> {
    pub game_biz: &'a str,
    pub lang: &'a str,
    pub region: &'a str,
    pub uid: &'a str,
}

#[derive(Serialize)]
pub struct BadgeLogoutReq<'a> {
    pub game_biz: &'a str,
    pub lang: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BadgeRegion {
    pub region: String,
    pub region_name: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BadgeRegionListData {
    pub list: Vec<BadgeRegion>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BadgeLogoutData {}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BadgeRole {
    #[serde(deserialize_with = "flex_string")]
    pub game: String,
    #[serde(deserialize_with = "flex_string")]
    pub region: String,
    #[serde(deserialize_with = "flex_string")]
    pub game_uid: String,
    #[serde(deserialize_with = "flex_string")]
    pub game_biz: String,
    #[serde(deserialize_with = "flex_i64")]
    pub level: i64,
    #[serde(deserialize_with = "flex_string")]
    pub nickname: String,
    #[serde(deserialize_with = "flex_string")]
    pub region_name: String,
    #[serde(deserialize_with = "flex_i64")]
    pub r#type: i64,
    #[serde(deserialize_with = "flex_string")]
    pub account_id: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct IndexV2Data {
    pub is_bind: bool,
    pub avatar: String,
    #[serde(deserialize_with = "flex_string")]
    pub region: String,
    #[serde(deserialize_with = "flex_i64")]
    pub uid: i64,
    #[serde(deserialize_with = "flex_i64")]
    pub gender: i64,
    pub third_party_user_info: ThirdPartyUser,
}

impl IndexV2Data {
    pub fn linked(&self) -> bool {
        let info = &self.third_party_user_info;
        self.is_bind || !info.open_id.is_empty() || (!info.platform.is_empty() && info.platform != super::PLATFORM_UNLINKED)
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetLoginInfoData {
    pub ext: LoginInfoExt,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct LoginInfoExt {
    pub display_name: String,
    pub avatar_url: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BindResult {
    pub is_succ: bool,
    pub linked_nickname: String,
}

#[derive(Serialize)]
pub struct UnbindV2Req<'a> {
    pub region: &'a str,
    pub uid: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct DoormanLogoutData {
    pub is_succ: bool,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RewardEntry {
    pub reward_id: String,
    pub status: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RewardIndexData {
    pub reward_list: Vec<RewardEntry>,
}

#[derive(Serialize)]
pub struct AwardReq<'a> {
    pub reward_id: &'a str,
    pub game_biz: &'a str,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AwardData {
    pub reward_id: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct WebExchangeCdkeyData {}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum NapRewardStatus {
    StatusNotBound,
    StatusCanReceive,
    StatusReceived,
    StatusDiscordOccupied,
    #[default]
    #[serde(other)]
    StatusUnknown,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct NapRewardIndexData {
    pub status: NapRewardStatus,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct NapReceiveRewardData {}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AgeGateLoadTicketRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: AgeGateLoadTicketData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AwardRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: AwardData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BadgeLogoutRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: BadgeLogoutData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BadgeRegionListRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: BadgeRegionListData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CheckSmartCaptchaRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CheckSmartCaptchaData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateActionTicketRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CreateActionTicketData,
    #[serde(skip)]
    pub aigis: String,
    #[serde(skip)]
    pub verify: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetActionTicketInfoRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GetActionTicketInfoData,
    #[serde(skip)]
    pub aigis: String,
    #[serde(skip)]
    pub verify: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateAuthTicketBySTokenRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CreateAuthTicketBySTokenData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateBySmartCaptchaTicketRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CreateBySmartCaptchaTicketData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateEmailCaptchaByActionTicketRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CreateEmailCaptchaByActionTicketData,
    #[serde(skip)]
    pub aigis: String,
    #[serde(skip)]
    pub verify: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateLoginCaptchaRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CreateLoginCaptchaData,
    #[serde(skip)]
    pub aigis: String,
    #[serde(skip)]
    pub verify: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CreateQRLoginRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CreateQRLoginData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct DeviceGrantRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: DeviceGrantData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct DoormanLogoutRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: DoormanLogoutData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GameLoginRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GameLoginData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetActionTicketBySTokenRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GetActionTicketBySTokenData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetConfigRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GetConfigData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetCrossTokenUrlBySTokenRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GetCrossTokenUrlBySTokenData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetExtListRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GetExtListData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetFpRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GetFpData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetLoginInfoRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GetLoginInfoData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetLTokenBySTokenRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GetLTokenBySTokenData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetMultiTokenByLoginTicketRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GetMultiTokenByLoginTicketData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GetSwitchStatusRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GetSwitchStatusData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct IndexV2Rsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: IndexV2Data,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct IsMobileRegistrableRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: IsMobileRegistrableData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct LoginRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: LoginData,
    #[serde(skip)]
    pub aigis: String,
    #[serde(skip)]
    pub verify: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct LogoutRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: LogoutData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct NapReceiveRewardRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: NapReceiveRewardData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct NapRewardIndexRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: NapRewardIndexData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct PreGrantByTicketRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: PreGrantByTicketData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct QrcodeFetchRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: QrcodeFetchData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct QrcodeQueryRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: QrcodeQueryData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct QueryQRLoginStatusRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: QueryQRLoginStatusData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RewardIndexRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: RewardIndexData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct RiskyCheckRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: RiskyCheckData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ShieldLoginRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: ShieldLoginData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ThirdPartyBindingRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: ThirdPartyBindingData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct VerifyActionTicketPartlyRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: VerifyActionTicketPartlyData,
    #[serde(skip)]
    pub aigis: String,
    #[serde(skip)]
    pub verify: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct VerifyActionTicketRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: VerifyActionTicketData,
    #[serde(skip)]
    pub aigis: String,
    #[serde(skip)]
    pub verify: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GachaRecord {
    pub id: String,
    pub uid: String,
    pub gacha_type: String,
    pub gacha_id: String,
    pub item_id: String,
    pub item_type: String,
    pub rank_type: String,
    pub count: String,
    pub name: String,
    pub lang: String,
    pub time: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GachaLogData {
    pub page: String,
    pub size: String,
    pub total: String,
    pub region: String,
    pub region_time_zone: i64,
    pub list: Vec<GachaRecord>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GachaLogRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GachaLogData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct WebExchangeCdkeyRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: WebExchangeCdkeyData,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AccountProfileRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: AccountProfile,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AllRegionsRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: AllRegions,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct AuthKeyRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: AuthKey,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BadgeRoleRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: BadgeRole,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct BindResultRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: BindResult,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct CookieAccountInfoRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: CookieAccountInfo,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct GameRolesRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: GameRoles,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct TokenVerificationRsp {
    pub retcode: i64,
    pub message: String,
    #[serde(deserialize_with = "null_default")]
    pub data: TokenVerification,
}

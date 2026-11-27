mod badge;
mod cd_key;
mod device;
mod discord_link;
mod gacha;
mod game;
mod login;
mod session;
pub mod structs;
mod token;
mod verifier;

pub use discord_link::DiscordLink;
pub use session::Session;
pub use structs::*;

use crate::Region;
use crate::games::Game;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThirdParty {
    Apple,
    Discord,
    Facebook,
    GameCenter,
    Google,
    Sony,
    Steam,
    Twitter,
    Xbox,
}

impl ThirdParty {
    pub fn as_str(self) -> &'static str {
        match self {
            ThirdParty::Apple => "ap",
            ThirdParty::Discord => "dc",
            ThirdParty::Facebook => "fb",
            ThirdParty::GameCenter => "gc",
            ThirdParty::Google => "gl",
            ThirdParty::Sony => "sn",
            ThirdParty::Steam => "nt",
            ThirdParty::Twitter => "tw",
            ThirdParty::Xbox => "cx",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionType {
    AgeGateParent,
    Appeal,
    AppealRebindMobile,
    AppealRebindMobileEnd,
    Auto,
    BindEmail,
    BindGuardian,
    BindMobile,
    BindRealname,
    BindThirdParty,
    BindUsername,
    ChangePassword,
    DeleteAccount,
    ForgetPassword,
    GameAuth,
    KoreaBindGuardian,
    KoreaRealname,
    Login,
    LoginByCaptcha,
    LoginByEmail,
    LoginByFlash,
    LoginByPassword,
    LoginVerify,
    ReactivateAccount,
    RealName,
    RebindEmail,
    RebindMobile,
    RebindMobileEnd,
    Regist,
    RegistByEmail,
    UnbindMobile,
    UnbindThirdParty,
    VerifyComponent,
}

impl ActionType {
    pub fn as_str(self) -> &'static str {
        match self {
            ActionType::AgeGateParent => "age_gate_parent",
            ActionType::Appeal => "appeal",
            ActionType::AppealRebindMobile => "appeal_rebind_mobile",
            ActionType::AppealRebindMobileEnd => "appeal_rebind_mobile_end",
            ActionType::Auto => "auto",
            ActionType::BindEmail => "bind_email",
            ActionType::BindGuardian => "bind_guardian",
            ActionType::BindMobile => "bind_mobile",
            ActionType::BindRealname => "bind_realname",
            ActionType::BindThirdParty => "bind_thirdparty",
            ActionType::BindUsername => "bind_username",
            ActionType::ChangePassword => "change_password",
            ActionType::DeleteAccount => "delete_account",
            ActionType::ForgetPassword => "forget_password",
            ActionType::GameAuth => "game_auth",
            ActionType::KoreaBindGuardian => "korea_bind_guardian",
            ActionType::KoreaRealname => "korea_realname",
            ActionType::Login => "login",
            ActionType::LoginByCaptcha => "login_by_captcha",
            ActionType::LoginByEmail => "login_by_email",
            ActionType::LoginByFlash => "login_by_flash",
            ActionType::LoginByPassword => "login_by_password",
            ActionType::LoginVerify => "login_verfiy",
            ActionType::ReactivateAccount => "reactivate_account",
            ActionType::RealName => "real_name",
            ActionType::RebindEmail => "rebind_email",
            ActionType::RebindMobile => "rebind_mobile",
            ActionType::RebindMobileEnd => "rebind_mobile_end",
            ActionType::Regist => "regist",
            ActionType::RegistByEmail => "regist_by_email",
            ActionType::UnbindMobile => "unbind_mobile",
            ActionType::UnbindThirdParty => "unbind_thirdparty",
            ActionType::VerifyComponent => "verify_for_component",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum VerifyMethod {
    Xbox = -2,
    Psn = -1,
    Unknown = 0,
    Mobile = 1,
    Email = 2,
    Google = 20,
    Facebook = 21,
    Apple = 22,
    Twitter = 23,
    GameCenter = 24,
    Discord = 25,
    Password = 32,
}

pub const ACTION_TICKET_STATUS_NEW: &str = "StatusNew";
pub const ACTION_TICKET_STATUS_VERIFIED: &str = "StatusVerified";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum AgeGroup {
    Unset = 0,
    Child = 1,
    Teen = 2,
}

impl AgeGroup {
    pub fn from_i64(value: i64) -> AgeGroup {
        match value {
            1 => AgeGroup::Child,
            2 => AgeGroup::Teen,
            _ => AgeGroup::Unset,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum UserTicketStatus {
    New = 0,
    BirthdayRequired = 1,
    BirthdayAllowed = 2,
    ParentRequired = 3,
    ParentPending = 4,
    ParentMinorBlocked = 5,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RiskyAction {
    Login,
    DeviceGrant,
}

impl RiskyAction {
    pub fn as_str(self) -> &'static str {
        match self {
            RiskyAction::Login => "login",
            RiskyAction::DeviceGrant => "device_grant",
        }
    }

    pub fn api_name(self) -> &'static str {
        match self {
            RiskyAction::Login => "/shield/api/login",
            RiskyAction::DeviceGrant => "/device/api/preGrantByTicket",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthAppId {
    WebviewGacha,
    Csc,
    Apicdkey,
}

impl AuthAppId {
    pub fn as_str(self) -> &'static str {
        match self {
            AuthAppId::WebviewGacha => "webview_gacha",
            AuthAppId::Csc => "csc",
            AuthAppId::Apicdkey => "apicdkey",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppId {
    Web,
    Launcher,
}

impl AppId {
    pub fn as_str(self) -> &'static str {
        match self {
            AppId::Web => PLATFORM_APP_ID,
            AppId::Launcher => LAUNCHER_APP_ID,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GachaType {
    Hk4eNovice,
    Hk4eStandard,
    Hk4eCharacter,
    Hk4eWeapon,
    Hk4eCharacter2,
    Hk4eChronicled,
    HkrpgStandard,
    HkrpgNovice,
    HkrpgCharacter,
    HkrpgWeapon,
    HkrpgFateCharacter,
    HkrpgFateWeapon,
    NapStandard,
    NapCharacter,
    NapWeapon,
    NapBangboo,
    NapExclusiveRescreening,
    NapReverberation,
    Bh3Expansion,
    Bh3Focused,
    Bh3Theme,
    Bh3Foundational,
}

impl GachaType {
    pub fn as_str(self) -> &'static str {
        match self {
            GachaType::Hk4eNovice => "100",
            GachaType::Hk4eStandard => "200",
            GachaType::Hk4eCharacter => "301",
            GachaType::Hk4eWeapon => "302",
            GachaType::Hk4eCharacter2 => "400",
            GachaType::Hk4eChronicled => "500",
            GachaType::HkrpgStandard => "1",
            GachaType::HkrpgNovice => "2",
            GachaType::HkrpgCharacter => "11",
            GachaType::HkrpgWeapon => "12",
            GachaType::HkrpgFateCharacter => "21",
            GachaType::HkrpgFateWeapon => "22",
            GachaType::NapStandard => "1",
            GachaType::NapCharacter => "2",
            GachaType::NapWeapon => "3",
            GachaType::NapBangboo => "5",
            GachaType::NapExclusiveRescreening => "102",
            GachaType::NapReverberation => "103",
            GachaType::Bh3Expansion | GachaType::Bh3Focused | GachaType::Bh3Theme | GachaType::Bh3Foundational => "",
        }
    }
}

pub(crate) const HK4E_HOST: &str = "https://sg-hk4e-api.hoyoverse.com";
pub(crate) const PUBLIC_HOST: &str = "https://sg-public-api.hoyoverse.com";
pub(crate) const REWARD_ID: &str = "1001";
pub(crate) const REWARD_DONE: &str = "RS_DONE";
pub const PLATFORM_UNLINKED: &str = "PTInvalid";

pub(crate) struct LinkConfig {
    pub(crate) game_biz: &'static str,
    pub(crate) host: &'static str,
    pub(crate) index: &'static str,
    pub(crate) bind: &'static str,
    pub(crate) unbind: &'static str,
    pub(crate) oauth: &'static str,
    pub(crate) exchange: &'static str,
    pub(crate) login_info: &'static str,
    pub(crate) logout: &'static str,
    pub(crate) reward_index: &'static str,
    pub(crate) reward_award: &'static str,
}

pub(crate) fn link_config(game: Game) -> Option<LinkConfig> {
    Some(match game {
        Game::Hk4e => LinkConfig {
            game_biz: "hk4e_global",
            host: HK4E_HOST,
            index: "/event/ring/v1/hk4e_global/discord/discord_hk4e_bot/index_v2?platform=5&game=hk4e",
            bind: "/event/ring/v1/hk4e_global/discord/discord_hk4e_bot/bind_v2?platform=5&game=hk4e",
            unbind: "/event/ring/v1/hk4e_global/discord/discord_hk4e_bot/unbind_v2?platform=5&game=hk4e",
            oauth: "/event/doorman/v1/event/hk4e_bot/7/auth",
            exchange: "/event/doorman/v1/event/hk4e_bot/discord/exchange/",
            login_info: "/event/doorman/v1/event/hk4e_bot/7/get_login_info",
            logout: "/event/doorman/v1/event/hk4e_bot/7/logout",
            reward_index: "/event/elinkdiscord/v1/hk4e_global/index",
            reward_award: "/event/elinkdiscord/v1/hk4e_global/award",
        },
        Game::Hkrpg => LinkConfig {
            game_biz: "hkrpg_global",
            host: PUBLIC_HOST,
            index: "/event/ring/v1/hkrpg_global/discord_rpg/discord_hkrpg_pro_bot/index_v2?platform=6",
            bind: "/event/ring/v1/hkrpg_global/discord_rpg/discord_hkrpg_pro_bot/bind_v2?platform=6",
            unbind: "/event/ring/v1/hkrpg_global/discord_rpg/discord_hkrpg_pro_bot/unbind_v2?platform=6",
            oauth: "/event/doorman/v1/event/hkrpg_pro_bot/discord/auth",
            exchange: "/event/doorman/v1/event/hkrpg_pro_bot/discord/exchange/",
            login_info: "/event/doorman/v1/event/hkrpg_pro_bot/7/get_login_info",
            logout: "/event/doorman/v1/event/hkrpg_pro_bot/7/logout",
            reward_index: "/event/elinkdiscord/v1/hkrpg_global/index",
            reward_award: "/event/elinkdiscord/v1/hkrpg_global/award",
        },
        Game::Bh3 => LinkConfig {
            game_biz: "bh3_global",
            host: PUBLIC_HOST,
            index: "/event/ring/v1/bh3_global/discord/discord_bh3_bot/index_v2",
            bind: "/event/ring/v1/bh3_global/discord/discord_bh3_bot/bind_v2",
            unbind: "/event/ring/v1/bh3_global/discord/discord_bh3_bot/unbind_v2",
            oauth: "/event/doorman/v1/event/bh3_bot/discord/auth",
            exchange: "/event/doorman/v1/event/bh3_bot/discord/exchange/",
            login_info: "/event/doorman/v1/event/bh3_bot/7/get_login_info",
            logout: "/event/doorman/v1/event/bh3_bot/7/logout",
            reward_index: "/event/elinkdiscord/v1/bh3_global/index",
            reward_award: "/event/elinkdiscord/v1/bh3_global/award",
        },
        Game::Nap => LinkConfig {
            game_biz: "nap_global",
            host: PUBLIC_HOST,
            index: "/event/ring/v1/nap_global/discord/discord_zzz_bot/index_v2",
            bind: "/event/ring/v1/nap_global/discord/discord_zzz_bot/bind_v2",
            unbind: "/event/ring/v1/nap_global/discord/discord_zzz_bot/unbind_v2",
            oauth: "/event/doorman/v1/event/zzz_bot/discord/auth",
            exchange: "/event/doorman/v1/event/zzz_bot/discord/exchange/",
            login_info: "/event/doorman/v1/event/zzz_bot/7/get_login_info",
            logout: "/event/doorman/v1/event/zzz_bot/7/logout",
            reward_index: "/event/elinkdiscord/v1/nap_global/index",
            reward_award: "/event/elinkdiscord/v1/nap_global/award",
        },
        _ => return None,
    })
}

pub(crate) const NAP_REWARD_BASE: &str = "https://sg-act-public-api.hoyoverse.com/event/zzzdiscord";
pub(crate) const NAP_REWARD_INDEX: &str = "/index";
pub(crate) const NAP_REWARD_RECEIVE: &str = "/receive_reward";
pub(crate) const NAP_REWARD_SOURCE_WEB: &str = "1";
pub(crate) const ACT_ORIGIN: &str = "https://act.hoyoverse.com";
pub(crate) const ACT_REFERER: &str = "https://act.hoyoverse.com/";
pub(crate) const BADGE_BASE: &str = "https://sg-act-public-api.hoyolab.com/common/badge/v1";
pub(crate) const BADGE_LOGIN_INFO: &str = "/login/info";
pub(crate) const BADGE_LOGIN_ACCOUNT: &str = "/login/account";
pub(crate) const BADGE_LOGIN_AUTHKEY: &str = "/login/authKey";
pub(crate) const BADGE_LOGOUT: &str = "/logout";
pub(crate) const BADGE_REGION_LIST: &str = "/region/list";
pub(crate) const EVENT_TOKEN_PREFIX: &str = "e_";

pub(crate) struct CdKeyApi {
    pub(crate) url: &'static str,
    pub(crate) origin: &'static str,
    pub(crate) post: bool,
}

pub(crate) fn cdkey_api(game: Game) -> Option<CdKeyApi> {
    Some(match game {
        Game::Hk4e => CdKeyApi {
            url: "https://public-operation-hk4e.hoyoverse.com/common/apicdkey/api/webExchangeCdkey",
            origin: "https://genshin.hoyoverse.com",
            post: false,
        },
        Game::Hkrpg => CdKeyApi {
            url: "https://public-operation-hkrpg.hoyoverse.com/common/apicdkey/api/webExchangeCdkeyRisk",
            origin: "https://hsr.hoyoverse.com",
            post: true,
        },
        Game::Nap => CdKeyApi {
            url: "https://public-operation-nap.hoyoverse.com/common/apicdkey/api/webExchangeCdkeyRisk",
            origin: "https://zenless.hoyoverse.com",
            post: true,
        },
        _ => return None,
    })
}

pub(crate) struct GachaApi {
    pub(crate) base: &'static str,
    pub(crate) game_biz: &'static str,
}

pub(crate) fn cn_cdkey_host(game: Game) -> Option<&'static str> {
    Some(match game {
        Game::Hk4e => "https://hk4e-api.mihoyo.com",
        Game::Hkrpg => "https://hkrpg-api.mihoyo.com",
        Game::Nap => "https://nap-api.mihoyo.com",
        Game::Bh3 => "https://bh3-api.mihoyo.com",
        _ => return None,
    })
}

pub(crate) fn gacha_api(game: Game, region: Region) -> Option<GachaApi> {
    Some(match (game, region) {
        (Game::Hk4e, Region::Global) => GachaApi { base: "https://public-operation-hk4e-sg.hoyoverse.com/gacha_info/api/", game_biz: "hk4e_global" },
        (Game::Hk4e, Region::China) => GachaApi { base: "https://public-operation-hk4e.mihoyo.com/gacha_info/api/", game_biz: "hk4e_cn" },
        (Game::Hkrpg, Region::Global) => {
            GachaApi { base: "https://public-operation-hkrpg-sg.hoyoverse.com/common/gacha_record/api/", game_biz: "hkrpg_global" }
        }
        (Game::Hkrpg, Region::China) => GachaApi { base: "https://public-operation-hkrpg.mihoyo.com/common/gacha_record/api/", game_biz: "hkrpg_cn" },
        (Game::Nap, Region::Global) => GachaApi { base: "https://public-operation-nap-sg.hoyoverse.com/common/gacha_record/api/", game_biz: "nap_global" },
        (Game::Nap, Region::China) => GachaApi { base: "https://public-operation-nap.mihoyo.com/common/gacha_record/api/", game_biz: "nap_cn" },
        (Game::Bh3, Region::Global) => GachaApi { base: "", game_biz: "bh3_global" },
        (Game::Bh3, Region::China) => GachaApi { base: "", game_biz: "bh3_cn" },
        _ => return None,
    })
}

pub(crate) fn challenge_headers(resp: &reqwest::Response) -> (String, String) {
    let header = |name: &str| resp.headers().get(name).and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
    (header("x-rpc-aigis"), header("x-rpc-verify"))
}

pub(crate) fn rpc(session: &Session, req: reqwest::RequestBuilder, captcha: Option<&crate::Captcha>) -> reqwest::RequestBuilder {
    let mut req = req
        .header("x-rpc-app_id", &session.app_id)
        .header("x-rpc-game_biz", &session.game_biz)
        .header("x-rpc-language", &session.language)
        .header("x-rpc-client_type", CLIENT_TYPE)
        .header("x-rpc-sdk_version", SDK_VERSION)
        .header("x-rpc-app_version", APP_VERSION)
        .header("x-rpc-aigis_v4", "true")
        .header("x-rpc-age_gate", "true")
        .header("x-rpc-device_id", crate::util::pct(&session.device_id))
        .header("x-rpc-device_fp", crate::util::pct(&session.device_fp))
        .header("x-rpc-domain_redirect", "true");
    if let Some(crate::Captcha::Aigis { aigis, verify }) = captcha {
        if !aigis.is_empty() {
            req = req.header("x-rpc-aigis", aigis);
        }
        if !verify.is_empty() {
            req = req.header("x-rpc-verify", verify);
        }
    }
    req
}

pub(crate) const GAME_LOGIN_KEY: &str = RSA_PUBKEY_CN;
pub(crate) const QRCODE_DEVICE_FP: &str = "38d7fa104e5d7";
pub(crate) const QRCODE_DEVICE_ID: &str = "586f1440-856a-4243-8076-2b0a12314197";
pub(crate) const CN_DEVICE_FP: &str = "38d7fff8fd68c";
pub(crate) const CN_DEVICE_ID: &str = "469af8a4-0754-4a3c-a999-dec592f00894";
pub(crate) const CN_DEVICE_MODEL: &str = "Firefox%20131.0";
pub(crate) const CN_DEVICE_NAME: &str = "Firefox";

pub(crate) fn game_headers(req: reqwest::RequestBuilder, game_biz: &str) -> reqwest::RequestBuilder {
    req.header("x-rpc-client_type", "1").header("x-rpc-channel_id", "1").header("x-rpc-device_id", GAME_DEVICE_ID).header("x-rpc-game_biz", game_biz)
}

pub(crate) fn stoken_cookie(mid: &str, stoken: &str) -> String { format!("stuid={mid};stoken={stoken};mid={mid}") }

pub(crate) fn ltoken_cookie(aid: &str, mid: &str, ltoken: &str) -> String {
    if !ltoken.starts_with(V2_TOKEN_PREFIX) {
        return format!("ltuid={aid};ltoken={ltoken}");
    }
    if mid.is_empty() { format!("ltuid_v2={aid};ltoken_v2={ltoken}") } else { format!("ltuid_v2={aid};ltmid_v2={mid};ltoken_v2={ltoken}") }
}

pub(crate) fn account_cookie(session: &Session) -> String {
    let ltoken = session.ltoken.as_deref().unwrap_or_default();
    let cookie_token = session.cookie_token.as_deref().unwrap_or_default();
    let v2 = ltoken.starts_with(V2_TOKEN_PREFIX) || cookie_token.starts_with(V2_TOKEN_PREFIX);
    let mut parts: Vec<String> = Vec::new();
    if !session.aid.is_empty() {
        if v2 {
            parts.push(format!("ltuid_v2={0};account_id_v2={0}", session.aid));
        } else {
            parts.push(format!("ltuid={0};account_id={0}", session.aid));
        }
    }
    if !session.mid.is_empty() {
        parts.push(format!("ltmid_v2={0};account_mid_v2={0}", session.mid));
    }
    if !ltoken.is_empty() {
        parts.push(if v2 { format!("ltoken_v2={ltoken}") } else { format!("ltoken={ltoken}") });
    }
    if !cookie_token.is_empty() {
        parts.push(if v2 { format!("cookie_token_v2={cookie_token}") } else { format!("cookie_token={cookie_token}") });
    }
    if !session.event_token.is_empty() {
        parts.push(session.event_token.clone());
    }
    parts.join(";")
}

pub(crate) fn cookie_token_cookie(aid: &str, mid: &str, cookie_token: &str) -> String {
    let base = format!("account_id={aid};cookie_token={cookie_token};account_id_v2={aid};cookie_token_v2={cookie_token}");
    if mid.is_empty() { base } else { format!("{base};account_mid_v2={mid}") }
}

pub(crate) fn apply_cookies(session: &mut Session) {
    let Ok(url) = reqwest::Url::parse(hosts(session.region).web_login) else {
        return;
    };
    for (name, value) in session.http.cookies(&url) {
        match name.as_str() {
            "account_id_v2" | "ltuid_v2" | "account_id" | "ltuid" => {
                if session.aid.is_empty() {
                    session.aid = value;
                }
            }
            "account_mid_v2" | "ltmid_v2" | "mid" => {
                if session.mid.is_empty() {
                    session.mid = value;
                }
            }
            "ltoken_v2" | "ltoken" => session.ltoken = Some(value),
            "cookie_token_v2" | "cookie_token" => session.cookie_token = Some(value),
            "stoken_v2" | "stoken" => session.stoken = Some(value),
            _ => {}
        }
    }
}

pub(crate) fn apply_login(session: &mut Session, rsp: &LoginData) {
    let info = if rsp.user_info.aid.is_empty() && !rsp.account_info.aid.is_empty() { &rsp.account_info } else { &rsp.user_info };
    if !info.aid.is_empty() {
        session.aid = info.aid.clone();
    }
    if !info.mid.is_empty() {
        session.mid = info.mid.clone();
    }
    if !rsp.token.token.is_empty() {
        session.stoken = Some(rsp.token.token.clone());
    }
    if !rsp.stoken.is_empty() {
        session.stoken = Some(rsp.stoken.clone());
    }
    for t in &rsp.token_list {
        if t.token_type == TOKEN_TYPE_STOKEN && !t.token.is_empty() {
            session.stoken = Some(t.token.clone());
        }
    }
    apply_cookies(session);
}

const REGION_EU: &[&str] = &[
    "AT", "BE", "BG", "CH", "CY", "CZ", "DE", "DK", "EE", "ES", "FI", "FR", "GB", "GR", "HR", "HU", "IE", "IS", "IT", "LI", "LT", "LU", "LV", "MT", "NL", "NO",
    "PL", "PT", "RO", "SE", "SI", "SK", "UA", "RU", "TR",
];
const REGION_US: &[&str] = &["US", "CA", "MX", "BR", "AR", "CL", "CO", "PE", "VE", "EC", "BO", "PY", "UY", "GT", "CR", "PA", "DO"];

pub(crate) fn region_host(country_code: &str) -> &'static str {
    if REGION_EU.contains(&country_code) {
        PASSPORT_EU
    } else if REGION_US.contains(&country_code) {
        PASSPORT_US
    } else {
        PASSPORT_SG
    }
}

#[cfg(feature = "hoyoverse")]
pub(crate) fn encrypt(pubkey_pem: &str, plaintext: &str) -> crate::Result<String> {
    use rsa::pkcs8::DecodePublicKey;
    let key = rsa::RsaPublicKey::from_public_key_pem(pubkey_pem).map_err(|e| crate::Error::Crypto(e.to_string()))?;
    let ct = key.encrypt(&mut rand::rngs::OsRng, rsa::Pkcs1v15Encrypt, plaintext.as_bytes()).map_err(|e| crate::Error::Crypto(e.to_string()))?;
    Ok(crate::util::base64_encode(&ct))
}

#[cfg(feature = "hoyoverse")]
pub(crate) const DS_SALT_OS: &str = "6s25p5ox5y14umn1p61aqyyvbvvl3lrt";
#[cfg(feature = "hoyoverse")]
pub(crate) const DS_SALT_CN: &str = "xV8v4Qu54lUKrEYFZkJhB8cuOh9Asafs";
#[cfg(feature = "hoyoverse")]
pub(crate) const DS_SALT_APP_LOGIN: &str = "IZPgfb0dRPtBeLuFkdDznSZ6f4wWt6y2";
#[cfg(feature = "hoyoverse")]
pub(crate) const DS_SALT_CN_SIGNIN: &str = "LyD1rXqMv2GJhnwdvCBjFOKGiKuLY3aO";

#[cfg(feature = "hoyoverse")]
pub(crate) fn ds(region: Region, body: &str, query: &str) -> String {
    use crate::util::{md5, now_s, rand_alpha, rand_range};
    let t = now_s();
    match region {
        Region::Global => {
            let r = rand_alpha(6);
            format!("{t},{r},{}", md5(&format!("salt={DS_SALT_OS}&t={t}&r={r}")))
        }
        Region::China => {
            let r = rand_range(100001, 200000);
            format!("{t},{r},{}", md5(&format!("salt={DS_SALT_CN}&t={t}&r={r}&b={body}&q={query}")))
        }
    }
}

#[cfg(feature = "hoyoverse")]
pub(crate) fn ds1(salt: &str) -> String {
    let t = crate::util::now_s();
    let r = crate::util::rand_alpha(6);
    format!("{t},{r},{}", crate::util::md5(&format!("salt={salt}&t={t}&r={r}")))
}

#[cfg(feature = "hoyoverse")]
pub(crate) fn ds_app_login(body: &str) -> String {
    let t = crate::util::now_s();
    let r = crate::util::rand_alnum(6);
    format!("{t},{r},{}", crate::util::md5(&format!("salt={DS_SALT_APP_LOGIN}&t={t}&r={r}&b={body}&q=")))
}

pub(crate) fn aigis_header(session_id: &str, mmt_json: &str) -> String { format!("{session_id};{}", crate::util::base64_encode(mmt_json.as_bytes())) }

pub(crate) fn risky_header(check_id: &str, challenge: &str, validate: &str) -> String {
    format!("id={check_id};c={challenge};s={validate}|jordan;v={validate}")
}

#[cfg(feature = "hoyoverse")]
pub(crate) fn game_sign(pairs: &[(&str, &str)], app_key: &str) -> String {
    let mut sorted: Vec<&(&str, &str)> = pairs.iter().collect();
    sorted.sort_by_key(|(k, _)| *k);
    let joined = sorted.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join("&");
    crate::util::hmac_sha256_hex(app_key.as_bytes(), joined.as_bytes())
}

pub(crate) struct Hosts {
    pub passport: &'static str,
    pub passport_static: &'static str,
    pub web_login: &'static str,
    pub device_fp: &'static str,
    pub cookie: &'static str,
    pub roles: &'static str,
    pub authkey: &'static str,
    pub game_account: &'static str,
}

pub(crate) const GLOBAL: Hosts = Hosts {
    passport: "https://sg-public-api.hoyoverse.com",
    passport_static: "https://sg-public-api-static.hoyoverse.com",
    web_login: "https://sg-public-api.hoyolab.com",
    device_fp: "https://sg-public-data-api.hoyoverse.com",
    cookie: "https://api-account-os.hoyolab.com/account",
    roles: "https://api-os-takumi.mihoyo.com",
    authkey: "https://api-account-os.hoyoverse.com",
    game_account: "https://api-account-os.hoyoverse.com",
};

pub(crate) const CHINA: Hosts = Hosts {
    passport: "https://passport-api.miyoushe.com",
    passport_static: "https://passport-api.miyoushe.com",
    web_login: "https://passport-api.miyoushe.com",
    device_fp: "https://public-data-api.mihoyo.com",
    cookie: "https://api-takumi.mihoyo.com/account",
    roles: "https://api-takumi.mihoyo.com",
    authkey: "https://api-takumi.mihoyo.com",
    game_account: "https://gameapi-account.mihoyo.com",
};

pub(crate) fn hosts(region: Region) -> Hosts {
    match region {
        Region::Global => GLOBAL,
        Region::China => CHINA,
    }
}

pub(crate) const PASSPORT_EU: &str = "https://passport-api-eu.hoyoverse.com";
pub(crate) const PASSPORT_US: &str = "https://passport-api-us.hoyoverse.com";
pub(crate) const PASSPORT_SG: &str = "https://passport-api-sg.hoyoverse.com";

pub(crate) const GET_CONFIG: &str = "/account/ma-passport/api/getConfig";
pub(crate) const GET_SWITCH_STATUS: &str = "/account/ma-passport/api/getSwitchStatus";
pub(crate) const LOGIN_BY_PASSWORD: &str = "/account/ma-passport/api/appLoginByPassword";
pub(crate) const WEB_LOGIN_BY_PASSWORD: &str = "/account/ma-passport/api/webLoginByPassword";
pub(crate) const LOGIN_BY_THIRD_PARTY: &str = "/account/ma-passport/api/appLoginByThirdParty";
pub(crate) const LOGIN_BY_AUTH_TICKET: &str = "/account/ma-passport/api/appLoginByAuthTicket";
pub(crate) const REGISTER_BY_EMAIL: &str = "/account/ma-passport/api/registerByEmail";
pub(crate) const REACTIVATE_ACCOUNT: &str = "/account/ma-passport/api/reactivateAccount";
pub(crate) const LOGOUT: &str = "/account/ma-passport/api/logout";
pub(crate) const VERIFY_STOKEN: &str = "/account/ma-passport/token/verifySToken";
pub(crate) const VERIFY_LTOKEN: &str = "/account/ma-passport/token/verifyLToken";
pub(crate) const VERIFY_COOKIE_TOKEN: &str = "/account/ma-passport/token/verifyCookieToken";
pub(crate) const GET_BY_STOKEN: &str = "/account/ma-passport/token/getBySToken";
pub(crate) const CROSS_TOKEN_URL_BY_STOKEN: &str = "/account/ma-passport/token/getCrossTokenUrlBySToken";

pub(crate) const CN_LOGIN_BY_PASSWORD: &str = "/account/ma-cn-passport/app/loginByPassword";
pub(crate) const CN_WEB_LOGIN_BY_PASSWORD: &str = "/account/ma-cn-passport/web/loginByPassword";
pub(crate) const CN_MOBILE_OTP: &str = "/account/ma-cn-verifier/verifier/createLoginCaptcha";
pub(crate) const CN_LOGIN_BY_MOBILE_CAPTCHA: &str = "/account/ma-cn-passport/web/loginByMobileCaptcha";
pub(crate) const CN_CREATE_QR_LOGIN: &str = "/account/ma-cn-passport/web/createQRLogin";
pub(crate) const CN_QUERY_QR_LOGIN: &str = "/account/ma-cn-passport/web/queryQRLoginStatus";

pub(crate) const VERIFY_ACTION_TICKET_PARTLY: &str = "/account/ma-verifier/api/verifyActionTicketPartly";

pub(crate) const RISKY_CHECK: &str = "/account/risky/api/check";
pub(crate) const PRE_GRANT_TICKET: &str = "/account/device/api/preGrantByTicket";
pub(crate) const DEVICE_GRANT: &str = "/account/device/api/grant";

pub(crate) const IS_MOBILE_REGISTRABLE: &str = "https://webapi.account.mihoyo.com/Api/is_mobile_registrable";
pub(crate) const CN_APP_ID: &str = "bll8iq97cem8";
pub(crate) const GAME_DEVICE_ID: &str = "D6AF5103-D297-4A01-B86A-87F87DS5723E";

pub(crate) struct GameSdk {
    pub shield_login: &'static str,
    pub game_login: &'static str,
    pub game_biz: &'static str,
    pub app_id: &'static str,
    pub app_key: &'static str,
}

pub(crate) fn game_sdk(game: Game, region: Region) -> Option<GameSdk> {
    Some(match (game, region) {
        (Game::Hk4e, Region::Global) => GameSdk {
            shield_login: "https://hk4e-sdk-os.hoyoverse.com/hk4e_global/mdk/shield/api/login",
            game_login: "https://hk4e-sdk-os.hoyoverse.com/hk4e_global/combo/granter/login/v2/login",
            game_biz: "hk4e_global",
            app_id: "4",
            app_key: "6a4c78fe0356ba4673b8071127b28123",
        },
        (Game::Hk4e, Region::China) => GameSdk {
            shield_login: "https://hk4e-sdk.mihoyo.com/hk4e_cn/mdk/shield/api/login",
            game_login: "https://hk4e-sdk.mihoyo.com/hk4e_cn/combo/granter/login/v2/login",
            game_biz: "hk4e_cn",
            app_id: "4",
            app_key: "d0d3a7342df2026a70f650b907800111",
        },
        (Game::Hkrpg, Region::Global) => GameSdk {
            shield_login: "https://hkrpg-sdk-os.hoyoverse.com/hkrpg_global/mdk/shield/api/login",
            game_login: "https://hkrpg-sdk-os.hoyoverse.com/hkrpg_global/combo/granter/login/v2/login",
            game_biz: "hkrpg_global",
            app_id: "11",
            app_key: "d74818dabd4182d4fbac7f8df1622648",
        },
        (Game::Hkrpg, Region::China) => GameSdk {
            shield_login: "https://hkrpg-sdk.mihoyo.com/hkrpg_cn/mdk/shield/api/login",
            game_login: "https://hkrpg-sdk.mihoyo.com/hkrpg_cn/combo/granter/login/v2/login",
            game_biz: "hkrpg_cn",
            app_id: "8",
            app_key: "4650f3a396d34d576c3d65df26415394",
        },
        (Game::Bh3, Region::Global) => GameSdk {
            shield_login: "https://bh3-sdk-os.hoyoverse.com/bh3_os/mdk/shield/api/login",
            game_login: "https://bh3-sdk-os.hoyoverse.com/bh3_os/combo/granter/login/v2/login",
            game_biz: "bh3_os",
            app_id: "8",
            app_key: "243187699ab762b682a2a2e50ba02285",
        },
        (Game::Bh3, Region::China) => GameSdk {
            shield_login: "https://api-sdk.mihoyo.com/bh3_cn/mdk/shield/api/login",
            game_login: "https://api-sdk.mihoyo.com/bh3_cn/combo/granter/login/v2/login",
            game_biz: "bh3_cn",
            app_id: "1",
            app_key: "0ebc517adb1b62c6b408df153331f9aa",
        },
        (Game::Nap, Region::Global) => GameSdk {
            shield_login: "https://nap-sdk-os.hoyoverse.com/nap_global/mdk/shield/api/login",
            game_login: "https://nap-sdk-os.hoyoverse.com/nap_global/combo/granter/login/v2/login",
            game_biz: "nap_global",
            app_id: "15",
            app_key: "ff0f2776bf515d79d1f8ff1fb98b2a06",
        },
        (Game::Nap, Region::China) => GameSdk {
            shield_login: "https://nap-sdk.mihoyo.com/nap_cn/mdk/shield/api/login",
            game_login: "https://nap-sdk.mihoyo.com/nap_cn/combo/granter/login/v2/login",
            game_biz: "nap_cn",
            app_id: "12",
            app_key: "4650f3a396d34d576c3d65df26415394",
        },
        _ => return None,
    })
}

pub(crate) const CREATE_ACTION_TICKET: &str = "/account/ma-verifier/api/createActionTicket";
pub(crate) const CREATE_EMAIL_CAPTCHA: &str = "/account/ma-verifier/api/createEmailCaptchaByActionTicket";
pub(crate) const VERIFY_ACTION_TICKET: &str = "/account/ma-verifier/api/verifyActionTicket";
pub(crate) const GET_ACTION_TICKET_INFO: &str = "/account/ma-verifier/api/getActionTicketInfo";
pub(crate) const CREATE_AUTH_TICKET_BY_STOKEN: &str = "/account/ma-verifier/api/createAuthTicketBySToken";
pub(crate) const AGE_GATE_LOAD_TICKET: &str = "/account/ma-verifier/api/age-gate/user/loadTicket";

pub(crate) const CHECK_SMART_CAPTCHA: &str = "/account/ma-aigis/api/checkSmartCaptcha";
pub(crate) const CREATE_BY_SMART_CAPTCHA: &str = "/account/ma-aigis/api/createBySmartCaptchaTicket";

pub(crate) mod cookie {
    pub(crate) const COOKIE_ACCOUNT_INFO_BY_STOKEN: &str = "/auth/api/getCookieAccountInfoBySToken";
    pub(crate) const LTOKEN_BY_STOKEN: &str = "/auth/api/getLTokenBySToken";
    pub(crate) const STOKEN_BY_GAME_TOKEN: &str = "/auth/api/getSTokenByGameToken";
    pub(crate) const COOKIE_ACCOUNT_INFO_BY_GAME_TOKEN: &str = "/auth/api/getCookieAccountInfoByGameToken";
    pub(crate) const ACTION_TICKET_BY_STOKEN: &str = "/auth/api/getActionTicketBySToken";
    pub(crate) const MULTI_TOKEN_BY_LOGIN_TICKET: &str = "/auth/api/getMultiTokenByLoginTicket";
    pub(crate) const USER_ACCOUNT_INFO_BY_COOKIE_TOKEN: &str = "/auth/api/getUserAccountInfoByCookieToken";
    pub(crate) const USER_ACCOUNT_INFO_BY_LTOKEN: &str = "/auth/api/getUserAccountInfoByLToken";
    pub(crate) const USER_GAME_ROLES_OF_REGION_BY_COOKIE_TOKEN: &str = "/account/binding/api/getUserGameRolesOfRegionByCookieToken";
    pub(crate) const GEN_AUTH_KEY: &str = "/binding/api/genAuthKey";
    pub(crate) const GEN_AUTHKEY_BY_COOKIE_TOKEN: &str = "/binding/api/genAuthKeyByCookieToken";
}

pub(crate) mod binding {
    pub(crate) const USER_GAME_ROLES_BY_LTOKEN: &str = "/binding/api/getUserGameRolesByLtoken";
    pub(crate) const USER_GAME_ROLES_BY_COOKIE_TOKEN: &str = "/binding/api/getUserGameRolesByCookieToken";
    pub(crate) const ALL_REGIONS: &str = "/account/binding/api/getAllRegions";
}

pub(crate) const WEB_LOGOUT: &str = "/account/ma-passport/api/logout";
pub(crate) const BIND_THIRD_PARTY: &str = "/account/ma-passport/api/bindThirdPartyByCookieToken";
pub(crate) const UNBIND_THIRD_PARTY: &str = "/account/ma-passport/api/unBindThirdPartyByCookieToken";
pub(crate) const UNBIND_MOBILE: &str = "/account/ma-passport/api/unBindMobile";
pub(crate) const CROSS_LOGIN_START: &str = "/account/ma-passport/token/crossLoginStart";
pub(crate) const CROSS_LOGOUT: &str = "/account/ma-passport/token/crossLogout";

pub(crate) mod cn_session {
    pub(crate) const TOKEN_BY_GAME_TOKEN: &str = "/account/ma-cn-session/app/getTokenByGameToken";
    pub(crate) const TOKEN_BY_STOKEN: &str = "/account/ma-cn-session/app/getTokenBySToken";
}

pub(crate) mod device_fp {
    pub(crate) const GET_FP: &str = "/device-fp/api/getFp";
    pub(crate) const GET_EXT_LIST: &str = "/device-fp/api/getExtList";
}

pub(crate) mod qrcode {
    pub(crate) const FETCH: &str = "/combo/panda/qrcode/fetch";
    pub(crate) const QUERY: &str = "/combo/panda/qrcode/query";
}

pub(crate) const PLATFORM_APP_ID: &str = "c9oqaq3s3gu8";
pub(crate) const LAUNCHER_APP_ID: &str = "ddxf6vlr1reo";
pub(crate) const PLATFORM_GAME_BIZ: &str = "account_os";
pub(crate) const SDK_VERSION: &str = "2.55.3";
pub(crate) const APP_VERSION: &str = "4.8.0";
pub(crate) const CLIENT_TYPE: &str = "4";
pub(crate) const DEVICE_FP_PLATFORM: &str = "2";
pub(crate) const FP_APP_NAME_OS: &str = "bbs_oversea";
pub(crate) const FP_APP_NAME_CN: &str = "bbs_cn";

pub(crate) const V2_TOKEN_PREFIX: &str = "v2_";
pub(crate) const TOKEN_TYPE_STOKEN: i64 = 1;
pub(crate) const TOKEN_TYPE_COOKIE_LTOKEN: i64 = 6;

pub(crate) const RSA_PUBKEY_PROD: &str = concat!(
    "-----BEGIN PUBLIC KEY-----\n",
    "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEA4PMS2JVMwBsOIrYWRluY\n",
    "wEiFZL7Aphtm9z5Eu/anzJ09nB00uhW+ScrDWFECPwpQto/GlOJYCUwVM/raQpAj\n",
    "/xvcjK5tNVzzK94mhk+j9RiQ+aWHaTXmOgurhxSp3YbwlRDvOgcq5yPiTz0+kSeK\n",
    "ZJcGeJ95bvJ+hJ/UMP0Zx2qB5PElZmiKvfiNqVUk8A8oxLJdBB5eCpqWV6CUqDKQ\n",
    "KSQP4sM0mZvQ1Sr4UcACVcYgYnCbTZMWhJTWkrNXqI8TMomekgny3y+d6NX/cFa6\n",
    "6jozFIF4HCX5aW8bp8C8vq2tFvFbleQ/Q3CU56EWWKMrOcpmFtRmC18s9biZBVR/\n",
    "8QIDAQAB\n",
    "-----END PUBLIC KEY-----",
);

pub(crate) const RSA_PUBKEY_CN: &str = concat!(
    "-----BEGIN PUBLIC KEY-----\n",
    "MIGfMA0GCSqGSIb3DQEBAQUAA4GNADCBiQKBgQDDvekdPMHN3AYhm/vktJT+YJr7\n",
    "cI5DcsNKqdsx5DZX0gDuWFuIjzdwButrIYPNmRJ1G8ybDIF7oDW2eEpm5sMbL9zs\n",
    "9ExXCdvqrn51qELbqj0XxtMTIpaCHFSI50PfPpTFV9Xt/hmyVwokoOXFlAEgCn+Q\n",
    "CgGs52bFoYMtyi+xEQIDAQAB\n",
    "-----END PUBLIC KEY-----",
);

pub mod retcode {
    pub const OK: i64 = 0;
    pub const INTERNAL_DATABASE_ERROR: i64 = -1;
    pub const TOKEN_INVALID: i64 = -100;
    pub const AUTHKEY_TIMEOUT: i64 = -101;
    pub const INVALID_PARENT_TOKEN: i64 = -101;
    pub const INVALID_ACCOUNT: i64 = -105;
    pub const INVALID_LANGUAGE: i64 = -108;
    pub const VISITS_TOO_FREQUENTLY: i64 = -110;
    pub const OTP_RATE_LIMITED: i64 = -119;
    pub const SERVICE_UNAVAILABLE: i64 = -502;
    pub const INTERNAL_ERROR: i64 = 1500;
    pub const AIGIS: i64 = 1034;
    pub const ACCOUNT_MUTED: i64 = 2010;
    pub const GEETEST_NOT_NEEDED: i64 = 30001;

    pub const INCORRECT_GAME_PASSWORD: i64 = -202;
    pub const INCORRECT_GAME_ACCOUNT: i64 = -216;

    pub const INVALID_VERIFY: i64 = -3003;
    pub const ACCOUNT_LOGIN_FAIL: i64 = -3004;
    pub const RATE_LIMITED: i64 = -3006;
    pub const AIGIS_FAIL: i64 = -3101;
    pub const GEETEST_FAILED: i64 = -3102;
    pub const BANNED_BY_RISK_CONTROL: i64 = -3105;
    pub const ACCOUNT_LOCKED: i64 = -3202;
    pub const USER_NOT_EXIST: i64 = -3203;
    pub const EMAIL_REGISTERED: i64 = -3204;
    pub const WRONG_OTP: i64 = -3205;
    pub const VERIFICATION_CODE_RATE_LIMITED: i64 = -3206;
    pub const WRONG_PASSWORD: i64 = -3208;
    pub const PASSWORD_NOT_SET: i64 = -3233;
    pub const NEW_DEVICE_VERIFICATION: i64 = -3239;
    pub const RISK_NEED_VERIFY_OTHER_REASON: i64 = -3240;
    pub const HYV_ACCOUNT_BINDED_SONY: i64 = -3261;
    pub const SONY_BINDED_HYV_ACCOUNT: i64 = -3262;
    pub const HYV_ACCOUNT_BINDED_CX: i64 = -3280;
    pub const CX_BINDED_HYV_ACCOUNT: i64 = -3281;
    pub const HYV_ACCOUNT_BINDED_THIRDPARTY: i64 = -3305;

    pub const INVALID_CHILD_TICKET: i64 = -4200;
    pub const BIRTHDAY_ALREADY_SET: i64 = -4201;
    pub const CHANGE_PARENT_EMAIL_NOT_ALLOWED: i64 = -4202;
    pub const INVALID_PARENT_TICKET: i64 = -4204;
    pub const INVALID_PAYLOAD: i64 = -4209;
    pub const AGE_GATE_LOGIN_RESTRICTED_CHALLENGE: i64 = -4212;
    pub const AGE_GATE_REGISTER_RESTRICTED_CHALLENGE: i64 = -4213;
    pub const INVALID_APPEAL_TICKET: i64 = -4215;
    pub const KWS_VERIFY_TOO_MANY: i64 = -4216;
    pub const NON_ADULT_BIRTHDAY_EXPECTED: i64 = -4223;
    pub const AGE_GATE_LOGIN_BLOCKED_CAN_APPEAL: i64 = -4225;
    pub const AGE_GATE_LOGIN_NEED_BIRTHDAY: i64 = -4227;
    pub const AGE_GATE_LOGIN_GAME_PERMISSION_DENIED: i64 = -4228;

    pub const ACTION_IN_COOLDOWN: i64 = -1004;
    pub const REDEMPTION_CODE_INVALID: i64 = -1065;
    pub const NOT_LOGGED_IN: i64 = -1071;
    pub const NO_GAME_ACCOUNT_BOUND: i64 = -1073;
    pub const APP_ONLY_ACTION: i64 = -1104;
    pub const REDEMPTION_EXPIRED: i64 = -2001;
    pub const REDEMPTION_MALFORMED: i64 = -2003;
    pub const REDEMPTION_INVALID: i64 = -2004;
    pub const REDEMPTION_MAX_USAGE: i64 = -2006;
    pub const REDEMPTION_REGION_LOCK: i64 = -2008;
    pub const REDEMPTION_GAME_LEVEL_TOO_LOW: i64 = -2011;
    pub const REDEMPTION_NOT_ACTIVATED: i64 = -2014;
    pub const REDEMPTION_COOLDOWN: i64 = -2016;
    pub const REDEMPTION_CLAIMED: i64 = -2017;
    pub const REDEMPTION_CLAIMED_BY_ACCOUNT: i64 = -2018;
    pub const REDEMPTION_LEVEL_TOO_LOW: i64 = -2021;
    pub const REWARD_ALREADY_CLAIMED: i64 = -5003;
}

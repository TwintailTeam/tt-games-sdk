mod discord_link;
mod game;
mod login;
mod session;
pub mod structs;

use crate::Region;
use crate::games::Game;

pub use discord_link::{AkiLink, HaruLink};
pub use session::Session;
pub use structs::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AkiServer {
    America,
    Europe,
    Asia,
    Hmt,
    Sea,
}

impl AkiServer {
    pub fn linking_id(self) -> u32 {
        match self {
            AkiServer::America => 1,
            AkiServer::Europe => 2,
            AkiServer::Asia => 3,
            AkiServer::Hmt => 4,
            AkiServer::Sea => 5,
        }
    }

    pub fn server_id(self) -> &'static str {
        match self {
            AkiServer::America => "591d6af3a3090d8ea00d8f86cf6d7501",
            AkiServer::Europe => "6eb2a235b30d05efd77bedb5cf60999e",
            AkiServer::Asia => "86d52186155b148b5c138ceb41be9650",
            AkiServer::Hmt => "919752ae5ea09c1ced910dd668a63ffb",
            AkiServer::Sea => "10cd7254d57e58ae560b15d51e34b4c8",
        }
    }

    pub const ALL: [AkiServer; 5] = [AkiServer::America, AkiServer::Europe, AkiServer::Asia, AkiServer::Hmt, AkiServer::Sea];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HaruServer {
    Tw,
    Jp,
    Kr,
    EnSea,
    EnEu,
    EnNa,
}

impl HaruServer {
    pub fn server_id(self) -> u32 {
        match self {
            HaruServer::Tw => 3,
            HaruServer::Jp => 4,
            HaruServer::Kr => 5,
            HaruServer::EnSea => 6,
            HaruServer::EnEu => 7,
            HaruServer::EnNa => 8,
        }
    }

    pub const ALL: [HaruServer; 6] = [HaruServer::Tw, HaruServer::Jp, HaruServer::Kr, HaruServer::EnSea, HaruServer::EnEu, HaruServer::EnNa];
}

pub(crate) struct Identity {
    pub client_id: &'static str,
    pub app_key: &'static str,
    pub product_key: &'static str,
    pub project_id: &'static str,
    pub product_login: &'static str,
    pub product_token: &'static str,
    pub channel_id: &'static str,
    pub auto_channel_id: &'static str,
}

pub(crate) struct WebIdentity {
    pub client_id: &'static str,
    pub app_key: &'static str,
    pub project_id: &'static str,
    pub product_id: &'static str,
    pub channel_id: &'static str,
}

pub(crate) fn identity(game: Game, region: Region) -> Option<Identity> {
    match (game, region) {
        (Game::Aki, Region::Global) => Some(Identity {
            client_id: "7rxmydkibzzsf12om5asjnoo",
            app_key: "32gh5r0p35ullmxrzzwk40ly",
            product_key: "5c063821193f41e09f1c4fdd7567dda3",
            project_id: "G153",
            product_login: "A1730",
            product_token: "A1725",
            channel_id: "240",
            auto_channel_id: "171",
        }),
        _ => None,
    }
}

pub(crate) fn web_identity(game: Game, region: Region) -> Option<WebIdentity> {
    match (game, region) {
        (Game::Aki, Region::Global) => Some(WebIdentity {
            client_id: "7rxmydkibzzsf12om5asjnoo",
            app_key: "32gh5r0p35ullmxrzzwk40ly",
            project_id: "G153",
            product_id: "A1822",
            channel_id: "173",
        }),
        (Game::Haru, Region::Global) => Some(WebIdentity {
            client_id: "6i59j963r80zx8ipmdo8mghd",
            app_key: "o4y4nw5ht6excp25adui84pk",
            project_id: "G143",
            product_id: "A1870",
            channel_id: "173",
        }),
        _ => None,
    }
}

pub(crate) fn kurobbs_game_id(game: Game) -> Option<&'static str> {
    match game {
        Game::Aki => Some("9"),
        Game::Haru => Some("2"),
        _ => None,
    }
}

pub(crate) const SDK_BASE: &str = "https://sdkapi.kurogame-service.com/sdkcom/v2";
pub(crate) const EMAIL_LOGIN: &str = "/login/emailPwd.lg";
pub(crate) const EMAIL_REGISTER: &str = "/login/emailRegister.lg";
pub(crate) const SEND_EMAIL: &str = "https://sdkapi.kurogame-service.com/sdkcom/email/send.lg";
pub(crate) const AUTO_LOGIN: &str = "/login/auto.lg";
pub(crate) const GET_TOKEN: &str = "/auth/getToken.lg";
pub(crate) const OAUTH_CODE: &str = "/user/oauth/code/generate.lg";
pub(crate) const OAUTH_SCOPE_LAUNCHER: &str = "launcher";
pub(crate) const ACTION_TYPE_REGISTER: &str = "REGISTER";

pub(crate) const LAUNCHER_BASE: &str = "https://pc-launcher-sdk-api.kurogame.net/game";
pub(crate) const QUERY_PLAYER_INFO: &str = "/queryPlayerInfo";
pub(crate) const QUERY_ROLE: &str = "/queryRole";

pub(crate) const KUROBBS_BASE: &str = "https://api.kurobbs.com";
pub(crate) const GET_SMS_CODE: &str = "/user/getSmsCodeForH5";
pub(crate) const SDK_LOGIN_CN: &str = "/user/sdkLogin";
pub(crate) const FIND_DEFAULT_ROLE: &str = "/user/role/findUserDefaultRole";
pub(crate) const KURO_VERSION: &str = "3.1.3";
pub(crate) const KURO_SOURCE: &str = "ios";

pub(crate) const API: &str = "https://wutheringwaves-discord-api.kurogames-global.com/api";
pub(crate) const CONFIG: &str = "/main/config";
pub(crate) const GET_USER_DATA: &str = "/main/getUserData";
pub(crate) const GET_SERVER_USER_DATA: &str = "/main/getServerUserData";
pub(crate) const BIND_GAME_ROLE: &str = "/main/bindGameRole";
pub(crate) const GET_DISCORD_DATA: &str = "/login/getDiscordData";
pub(crate) const BIND: &str = "/main/bind";
pub(crate) const UNTIE: &str = "/main/untie";

pub(crate) const PGR_API: &str = "https://punishinggrayraven-dc-api.kurogames-global.com/";
pub(crate) const PGR_CONFIG: &str = "api/config";
pub(crate) const PGR_LOGIN: &str = "api/login";
pub(crate) const PGR_USER_INFO: &str = "api/main/getUserInfo";
pub(crate) const PGR_DISCORD_DATA: &str = "api/discord/data";
pub(crate) const PGR_BIND: &str = "api/main/bind";
pub(crate) const PGR_UNTIE: &str = "api/main/untie";
pub(crate) const PGR_REDIRECT_URI: &str = "https://punishinggrayraven-dc.kurogames-global.com";
pub(crate) const PGR_LOGIN_SOURCE: &str = "sdk";

pub(crate) const DISCORD_REDIRECT_URI: &str = "https://wutheringwaves-dc.kurogames-global.com";
pub(crate) const DISCORD_AUTHORIZE: &str = "https://discord.com/oauth2/authorize";
pub(crate) const SDK_VERSION: &str = "2.6.1";
pub(crate) const SDK_PLATFORM: &str = "PC";
pub(crate) const WEB_VERSION: &str = "2.3.0";
pub(crate) const WEB_PLATFORM: &str = "h5";
pub(crate) const RESPONSE_TYPE_CODE: &str = "code";
pub(crate) const GRANT_TYPE_AUTH_CODE: &str = "authorization_code";

pub(crate) const SIGN_KEY_B64: &str = "a3Vyb2Rpc2NvcmQyMDI1MDE=";

pub mod retcode {
    pub const SDK_OK: i64 = 0;
    pub const SDK_GEETEST: i64 = 41000;
    pub const SDK_REALNAME: i64 = 71001;

    pub const DATA_ERROR: i64 = -999;
    pub const DATA_OK_HTTP: i64 = 200;
    pub const DATA_EXTERNAL_ERROR: i64 = 102;
    pub const DATA_CAPTCHA_ERROR: i64 = 130;
    pub const DATA_CAPTCHA_EXPIRED: i64 = 132;
    pub const DATA_TOKEN_INVALID: i64 = 220;
    pub const DATA_DANGER_ENV: i64 = 270;
    pub const DATA_BAD_REQUEST: i64 = 400;
    pub const DATA_SERVER_ERROR: i64 = 500;
    pub const LAUNCHER_ROLE_QUERY_FAILED: i64 = 1000;
    pub const LAUNCHER_RETRYING: i64 = 1005;
    pub const DATA_BAT_TOKEN_INVALID: i64 = 10903;

    pub const LINK_FAILED: i64 = 0;
    pub const LINK_OK: i64 = 1;
    pub const LINK_INVALID_PARAMS: i64 = 2;
    pub const LINK_EVENT_NOT_STARTED: i64 = 3;
    pub const LINK_EVENT_ENDED: i64 = 4;
    pub const LINK_EVENT_CLOSED: i64 = 5;
    pub const LINK_INVALID_SIGNATURE: i64 = 6;
    pub const LINK_INVALID_AUTH_CODE: i64 = 9;
    pub const LINK_INVALID_TOKEN: i64 = 10;
    pub const LINK_INVALID_HEADERS: i64 = 11;
    pub const LINK_USER_NOT_EXIST: i64 = 12;
    pub const LINK_ACCOUNT_ALREADY_LINKED: i64 = 13;
    pub const LINK_USER_DATA_FAILED: i64 = 14;
    pub const LINK_CHARACTER_ALREADY_LINKED: i64 = 16;
    pub const LINK_SYSTEM_MAINTENANCE: i64 = 17;
    pub const LINK_UNBIND_COOLDOWN: i64 = 18;
    pub const LINK_UNBIND_COOLDOWN_GAME: i64 = 19;
    pub const LINK_ROUTE_NOT_FOUND: i64 = 404;
    pub const LINK_EVENT_TOO_POPULAR: i64 = 500;
}

pub(crate) fn scramble_password(password: &str) -> String {
    let mut chars = crate::util::base64_encode(password.as_bytes()).into_bytes();
    let n = chars.len();
    for offset in [0usize, 1usize] {
        let mut i = offset;
        while i + 2 < n {
            chars.swap(i, i + 2);
            if i + 6 >= n {
                break;
            }
            i += 4;
        }
    }
    String::from_utf8(chars).unwrap_or_default()
}

pub(crate) fn sign_payload(fields: &[(&str, &str)], app_key: &str) -> String {
    let mut pairs: Vec<(&str, &str)> = fields.iter().copied().filter(|(k, v)| *k != "sign" && *k != "market" && !v.is_empty()).collect();
    pairs.sort_by(|a, b| a.0.cmp(b.0));
    let mut joined = String::new();
    for (k, v) in pairs {
        joined.push_str(k);
        joined.push('=');
        joined.push_str(v);
        joined.push('&');
    }
    joined.push_str(app_key);
    let mut digest = crate::util::md5(&joined).into_bytes();
    for (i, j) in [(1usize, 13usize), (5, 17), (7, 23)] {
        digest.swap(i, j);
    }
    String::from_utf8(digest).unwrap_or_default()
}

pub(crate) fn link_signature(timestamp_ms: i64) -> String {
    let key = crate::util::base64_decode(SIGN_KEY_B64).unwrap_or_default();
    let key_str = String::from_utf8(key.clone()).unwrap_or_default();
    let msg = format!("{timestamp_ms}{key_str}");
    crate::util::base64_encode(&crate::util::hmac_sha256(&key, msg.as_bytes()))
}

pub(crate) fn parse_timestamp_ms(value: &str) -> i64 {
    fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
        let y = if m <= 2 { y - 1 } else { y };
        let era = (if y >= 0 { y } else { y - 399 }) / 400;
        let yoe = y - era * 400;
        let mp = if m > 2 { m - 3 } else { m + 9 };
        let doy = (153 * mp + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146097 + doe - 719468
    }
    let bytes = value.as_bytes();
    let num = |a: usize, b: usize| -> i64 { value.get(a..b).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0) };
    if value.len() < 19 {
        return 0;
    }
    let (y, mo, d) = (num(0, 4), num(5, 7), num(8, 10));
    let (h, mi, s) = (num(11, 13), num(14, 16), num(17, 19));
    let mut offset = 0i64;
    if let Some(&sign) = bytes.get(19) {
        if sign == b'+' || sign == b'-' {
            let oh = num(20, 22);
            let om = if value.len() >= 24 { num(22, 24).max(num(23, 25)) } else { 0 };
            let om = if value.get(22..23) == Some(":") { num(23, 25) } else { om };
            offset = (oh * 3600 + om * 60) * if sign == b'-' { -1 } else { 1 };
        }
    }
    let epoch = days_from_civil(y, mo, d) * 86400 + h * 3600 + mi * 60 + s - offset;
    epoch * 1000
}

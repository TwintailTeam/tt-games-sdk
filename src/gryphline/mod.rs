mod binding;
mod cookie;
mod cred;
mod discord_link;
mod gacha;
mod login;
mod session;
pub mod structs;
mod u8;

use crate::Region;
use crate::games::Game;

pub use discord_link::DiscordLink;
pub use session::Session;
pub use structs::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThirdParty {
    Apple,
    Facebook,
    Google,
    Twitter,
}

impl ThirdParty {
    pub fn channel_id(self) -> i64 {
        match self {
            ThirdParty::Google => 2,
            ThirdParty::Facebook => 3,
            ThirdParty::Apple => 4,
            ThirdParty::Twitter => 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmailCodeType {
    Bind,
    Reset,
    Register,
    ThirdPartyBind,
    ForgotPassword,
}

impl EmailCodeType {
    pub fn as_i64(self) -> i64 {
        match self {
            EmailCodeType::Bind => 1,
            EmailCodeType::Reset => 2,
            EmailCodeType::Register => 3,
            EmailCodeType::ThirdPartyBind => 5,
            EmailCodeType::ForgotPassword => 7,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrantType {
    Client,
    Other,
}

impl GrantType {
    pub fn as_i64(self) -> i64 {
        match self {
            GrantType::Client => 0,
            GrantType::Other => 1,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharPoolType {
    Special,
    Standard,
    Beginner,
    Joint,
    Rerun,
}

impl CharPoolType {
    pub fn as_str(self) -> &'static str {
        match self {
            CharPoolType::Special => "E_CharacterGachaPoolType_Special",
            CharPoolType::Standard => "E_CharacterGachaPoolType_Standard",
            CharPoolType::Beginner => "E_CharacterGachaPoolType_Beginner",
            CharPoolType::Joint => "E_CharacterGachaPoolType_Joint",
            CharPoolType::Rerun => "E_CharacterGachaPoolType_Rerun",
        }
    }
}

pub(crate) struct Hosts {
    pub account: &'static str,
    pub binding: &'static str,
    pub u8: &'static str,
    pub web_api: &'static str,
    pub zonai: &'static str,
    pub act: &'static str,
}

pub(crate) fn gacha_host(game: Game, region: Region) -> Option<&'static str> {
    Some(match (game, region) {
        (Game::Beyond, Region::Global) => "https://ef-webview.gryphline.com",
        (Game::Beyond, Region::China) => "https://ef-webview.hypergryph.com",
        _ => return None,
    })
}

pub(crate) fn hosts(region: Region) -> Hosts {
    match region {
        Region::Global => Hosts {
            account: "https://as.gryphline.com",
            binding: "https://binding-api-account-prod.gryphline.com",
            u8: "https://u8.gryphline.com",
            web_api: "https://web-api.gryphline.com",
            zonai: "https://zonai.skport.com",
            act: "https://endfield.gryphline.com/act-server/channel-binding",
        },
        Region::China => Hosts {
            account: "https://as.hypergryph.com",
            binding: "https://binding-api-account-prod.hypergryph.com",
            u8: "https://u8.hypergryph.com",
            web_api: "https://web-api.skland.com",
            zonai: "https://zonai.skland.com",
            act: "https://endfield.gryphline.com/act-server/channel-binding",
        },
    }
}

pub(crate) const CRED_KIND: i64 = 1;

pub(crate) fn cred_app_code(region: Region) -> &'static str {
    match region {
        Region::Global => "6eb76d4e13aa36e6",
        Region::China => "4ca99fa6b56cc2ba",
    }
}

pub(crate) fn grant_app_code(region: Region) -> &'static str {
    match region {
        Region::Global => "3dacefa138426cfe",
        Region::China => "be36d44aa36bfb5b",
    }
}

pub(crate) fn generate_cred_path(region: Region) -> &'static str {
    match region {
        Region::Global => "/web/v1/user/auth/generate_cred_by_code",
        Region::China => "/api/v1/user/auth/generate_cred_by_code",
    }
}

pub(crate) const TOKEN_BY_EMAIL_PASSWORD: &str = "/user/auth/v1/token_by_email_password";
pub(crate) const TOKEN_BY_PHONE_PASSWORD: &str = "/user/auth/v1/token_by_phone_password";
pub(crate) const TOKEN_BY_THIRD_PARTY_TOKEN: &str = "/user/auth/v1/token_by_third_party_token";
pub(crate) const CHANNEL_TOKEN_BY_CODE: &str = "/third_party/v1/channel_token_by_code";
pub(crate) const TOKEN_BY_EXCHANGE_CODE: &str = "/user/auth/v1/token_by_exchange_code";
pub(crate) const EXCHANGE_CODE_BY_TOKEN: &str = "/user/info/v1/exchange_code_by_token";
pub(crate) const EXCHANGE_SOURCE: &str = "web";
pub(crate) const REGISTER: &str = "/user/auth/v1/register";
pub(crate) const FORGET_PASSWORD: &str = "/user/auth/v1/forget_password";
pub(crate) const SEND_EMAIL_CODE: &str = "/general/v1/send_email_code";
pub(crate) const USER_BASIC: &str = "/user/info/v1/basic";
pub(crate) const LOGOUT: &str = "/user/info/v1/logout";
pub(crate) const GRANT: &str = "/user/oauth2/v2/grant";
pub(crate) const GRANT_INFO: &str = "/user/oauth2/v1/grant_info";
pub(crate) const CANCEL_UNBIND_GRANT: &str = "/user/oauth2/v1/cancel_unbind_grant";

pub(crate) const U8_GRANT: &str = "/u8/user/auth/v2/grant";
pub(crate) const U8_TOKEN_BY_CHANNEL_TOKEN: &str = "/u8/user/auth/v2/token_by_channel_token";

pub(crate) const COOKIE_STORE_ACCOUNT_TOKEN: &str = "/cookie_store/account_token";
pub(crate) const ACCOUNT_TOKEN_COOKIE: &str = "HG_OAUTH_TOKEN";

pub(crate) const GACHA_CHAR_RECORD: &str = "/api/record/char";
pub(crate) const GACHA_CHAR_META: &str = "/api/record/char/meta";
pub(crate) const GACHA_WEAPON_POOL: &str = "/api/record/weapon/pool";
pub(crate) const GACHA_WEAPON_RECORD: &str = "/api/record/weapon";

pub(crate) const BINDING_LIST: &str = "/account/binding/v1/binding_list";
pub(crate) const TOKEN_BY_UID: &str = "/account/binding/v1/token_by_uid";
pub(crate) const U8_TOKEN_BY_UID: &str = "/account/binding/v1/u8_token_by_uid";
pub(crate) const SET_DEFAULT_ROLE: &str = "/account/binding/v1/set_default_role";

pub const CHANNEL: &str = "discord";

pub(crate) fn app_code(game: Game) -> Option<&'static str> {
    Some(match game {
        Game::Beyond => "endfield",
        Game::Ark => "arknights",
        Game::Popucom => "popucom",
        Game::Exastris => "exa",
        _ => return None,
    })
}

pub mod act {
    pub const LOGIN: &str = "/api/v1/login";
    pub const BINDING_INFO: &str = "/api/v1/binding/info";
    pub const OAUTH_AUTHORIZE: &str = "/api/v1/oauth/authorize";
    pub const OAUTH_CANCEL: &str = "/api/v1/oauth/cancel-pending-oauth";
    pub const BIND: &str = "/api/v1/bind";
    pub const UNBIND: &str = "/api/v1/unbind";
    pub const REWARD_CLAIM: &str = "/api/v1/reward/claim";
    pub const THEME: &str = "/api/v1/theme";
    pub const LOGOUT: &str = "/api/v1/logout";
}

pub mod retcode {
    pub const OK: i64 = 0;

    pub const ACCOUNT_REQUIRE_CAPTCHA: i64 = 1;
    pub const ACCOUNT_CAPTCHA_FAILED: i64 = 2;
    pub const ACCOUNT_INVALID_TOKEN: i64 = 3;
    pub const ACCOUNT_REQUIRE_TWO_STEP_VALIDATE: i64 = 5;
    pub const ACCOUNT_REQUIRE_ADVANCED_ACCOUNT: i64 = 6;
    pub const ACCOUNT_DELETING: i64 = 8;
    pub const ACCOUNT_BANNED: i64 = 10;
    pub const ACCOUNT_OPEN_ID_NOT_EXIST: i64 = 101;
    pub const ACCOUNT_OPEN_ID_DELETING: i64 = 102;

    pub const U8_ROLE_BANNED: i64 = 1;
    pub const U8_MAINTAINING: i64 = 2;
    pub const U8_INVALID_TOKEN: i64 = 3;
    pub const U8_NO_AUTHORITY: i64 = 5;
    pub const U8_REQUIRE_CAPTCHA: i64 = 6;
    pub const U8_INVALID_CAPTCHA: i64 = 7;
    pub const U8_INVALID_CODE: i64 = 8;
    pub const U8_INTERVENING: i64 = 9;
    pub const U8_ROLE_DELETING: i64 = 10;
    pub const U8_NO_ROLE: i64 = 101;

    pub const ROLE_ALREADY_BOUND: i64 = 103;
    pub const OPEN_ID_ALREADY_BOUND: i64 = 104;
    pub const UNBIND_TOO_FREQUENT: i64 = 107;
    pub const TOKEN_EXPIRED: i64 = 1004;
    pub const REAUTH_ACCOUNT_MISMATCH: i64 = 1005;
}

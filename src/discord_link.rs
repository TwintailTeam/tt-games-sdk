use crate::Result;

#[derive(Debug, Default, Clone)]
pub struct OAuthStep {
    pub url: String,
    pub redirect_prefix: String,
}

#[derive(Debug, Clone, Default)]
pub struct LinkStatus {
    pub linked: bool,
    pub discord_user_id: Option<String>,
    pub discord_name: Option<String>,
    pub reward_claimable: Option<bool>,
    pub oauth_pending: bool,
    pub pending_discord_id: Option<String>,
    pub unlink_allowed: Option<bool>,
}

#[allow(async_fn_in_trait)]
pub trait DiscordLink {
    async fn status(&mut self) -> Result<LinkStatus>;

    async fn begin_oauth(&mut self) -> Result<OAuthStep>;

    async fn finish_oauth(&mut self, redirect: Option<&str>) -> Result<()>;

    async fn claim_reward(&mut self) -> Result<()>;

    async fn unlink(&mut self) -> Result<()>;
}

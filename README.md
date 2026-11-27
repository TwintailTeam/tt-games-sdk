# tt-games-sdk

SDK for interacting with game publisher APIs.

Feature per publisher: `hoyoverse` (HoYoverse / miHoYo), `gryphline` (Gryphline / HyperGryph), `kurogames` (Kuro Games).
`rpc` (Discord Rich Presence) is on by default. `http` is shared and enabled by the publisher features.

## Installing

```toml
[dependencies]
tt-games-sdk = { git = "https://github.com/TwintailTeam/tt-games-sdk", branch = "main", features = ["hoyoverse"] }
```

## Usage

Discord Rich Presence (`rpc`):

```rust
use tt_games_sdk::rpc::{Activity, Assets, Client};

let mut client = Client::new("your_discord_app_id");
client.connect()?;
client.set_activity(&Activity::new().details("In the overworld").state("Exploring").assets(Assets::new().large_image("icon").large_text("Game")))?;
```

Account session (`hoyoverse`):

```rust
use tt_games_sdk::Region;
use tt_games_sdk::hoyoverse::Session;

let mut session = Session::new(Region::Global)?;
let login = session.web_login_by_password(&account, &password).await?;
if login.retcode == 0 {
    // session now holds the token/cookie family for further calls
}
```

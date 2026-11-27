#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Game {
    Hk4e,
    Hkrpg,
    Nap,
    Bh3,
    Aki,
    Haru,
    Beyond,
    Ark,
    Popucom,
    Exastris,
    Ss,
    AetherGazer,
    Nanagb,
}

impl Game {
    pub const ALL: [Game; 13] = [
        Game::Hk4e,
        Game::Hkrpg,
        Game::Nap,
        Game::Bh3,
        Game::Aki,
        Game::Haru,
        Game::Beyond,
        Game::Ark,
        Game::Popucom,
        Game::Exastris,
        Game::Ss,
        Game::AetherGazer,
        Game::Nanagb,
    ];
}

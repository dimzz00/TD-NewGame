//! Domain events consumed by presentation, audio and achievements.

/// Things that happened during a battle.
#[derive(Debug, Clone, PartialEq)]
pub enum GameEvent {
    /// A zombie died and awarded scrap.
    ZombieKilled {
        /// Zombie content id.
        zombie: String,
        /// Scrap awarded.
        scrap: f64,
    },
    /// A zombie reached the base.
    ZombieReachedBase {
        /// Zombie content id.
        zombie: String,
        /// Damage dealt.
        damage: f32,
    },
    /// A tower was built.
    TowerBuilt {
        /// Tower content id.
        tower: String,
    },
    /// A tower was destroyed.
    TowerDestroyed {
        /// Tower content id.
        tower: String,
    },
    /// A wave started.
    WaveStarted {
        /// 1-based wave number.
        index: u32,
    },
    /// A wave was cleared.
    WaveCleared {
        /// 1-based wave number.
        index: u32,
    },
    /// An active skill was cast.
    SkillCast {
        /// Skill content id.
        skill: String,
    },
    /// The battle ended.
    BattleEnded {
        /// Whether the player survived.
        won: bool,
    },
}

//! Deterministic fixed-step simulation shared by the client and headless runner.
mod combat;
mod level;
pub mod units;
pub use combat::{
    Armor, CombatFeedback, CombatStatus, Combatant, Duel, Equipment, Fighter, MAX_HEALTH,
    RaiderBehavior, Strike, Weapon,
};
pub use level::{CLEARING_TOP_LEFT, HeroInput, OBSTACLE_SPRITES, ObstacleSprite, Position};

pub const CLEARING_PNG: &[u8] = include_bytes!(env!("CLEARING_PNG"));

pub const TICKS_PER_SECOND: u16 = 60;

#[derive(Default)]
pub struct Simulation {
    pub seed: u64,
    pub tick: u64,
    pub duel: Duel,
}

impl Simulation {
    #[must_use]
    pub fn new(seed: u64) -> Self {
        Self {
            seed,
            ..Self::default()
        }
    }

    /// Advances exactly one fixed tick and returns its combat events in resolution order.
    pub fn step(&mut self, input: HeroInput) -> Vec<CombatFeedback> {
        level::march(input, &mut self.duel);
        let events = combat::fight(&mut self.duel, input.attack_target);
        self.tick += 1;
        events
    }
}

//! Shared fixed-step simulation. Both runners execute the same FixedUpdate schedule.
use bevy_app::{App, FixedUpdate, Plugin};
use bevy_ecs::prelude::*;
use bevy_time::{Fixed, Time};

mod enemy;
mod retinue;

pub use enemy::{
    HERO_ATTACK_DAMAGE, HERO_ATTACK_INTERVAL, HERO_ATTACK_RANGE, HERO_MAX_HEALTH, Hero, HeroAttack,
    RAIDER_MAX_HEALTH, Raider, RaiderState,
};

pub use retinue::{
    CLEARING_TOP_LEFT, Formation, GUARD_SLOTS, GUARDS, HeroInput, OBSTACLE_SPRITES, ObstacleSprite,
    Position, Retinue, SquadMovement, SquadOrders,
};

pub const CLEARING_PNG: &[u8] = include_bytes!(env!("CLEARING_PNG"));

pub const TICKS_PER_SECOND: u32 = 60;

#[derive(Resource, Debug, Default, PartialEq, Eq)]
pub struct Simulation {
    pub seed: u64,
    pub tick: u64,
}

#[derive(Default)]
pub struct SimulationPlugin {
    pub seed: u64,
}

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
            .insert_resource(Simulation {
                seed: self.seed,
                tick: 0,
            })
            .init_resource::<Retinue>()
            .init_resource::<HeroInput>()
            .init_resource::<SquadOrders>()
            .init_resource::<Raider>()
            .init_resource::<Hero>()
            .init_resource::<HeroAttack>()
            .add_systems(
                FixedUpdate,
                (
                    retinue::march,
                    enemy::detect_hero,
                    enemy::chase_hero,
                    enemy::attack_raider,
                    enemy::attack_hero,
                    advance_tick,
                )
                    .chain(),
            );
    }
}

fn advance_tick(mut simulation: ResMut<Simulation>) {
    simulation.tick += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_fixed_steps_advance_the_simulation() {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin { seed: 42 });
        app.update();
        app.world_mut().run_schedule(FixedUpdate);
        app.world_mut().run_schedule(FixedUpdate);
        app.update();
        assert_eq!(
            app.world().resource::<Simulation>(),
            &Simulation { seed: 42, tick: 2 }
        );
    }
}

use bevy_ecs::prelude::*;

use crate::{Position, Retinue};

pub const RAIDER_MAX_HEALTH: u16 = 100;
pub const RAIDER_DETECTION_RADIUS: f32 = 90.0;
pub const RAIDER_SPEED: f32 = 35.0;
pub const RAIDER_STOP_DISTANCE: f32 = 12.0;
pub const RAIDER_ATTACK_RANGE: f32 = 18.0;
pub const RAIDER_ATTACK_RELEASE_RANGE: f32 = 24.0;
pub const HERO_MAX_HEALTH: u16 = 100;
pub const RAIDER_ATTACK_DAMAGE: u16 = 10;
pub const RAIDER_WINDUP_SECONDS: f32 = 0.4;
pub const RAIDER_ATTACK_INTERVAL: f32 = 1.2;
pub const HERO_ATTACK_DAMAGE: u16 = 25;
pub const HERO_ATTACK_RANGE: f32 = 28.0;
pub const HERO_ATTACK_INTERVAL: f32 = 0.55;
pub const HERO_ATTACK_ARC_DOT: f32 = 0.5;

#[derive(Resource, Debug, Default)]
pub struct HeroAttack {
    pub target: Option<Position>,
    pub cooldown: f32,
}

#[derive(Resource, Debug, PartialEq, Eq)]
pub struct Hero {
    pub health: u16,
}

impl Default for Hero {
    fn default() -> Self {
        Self {
            health: HERO_MAX_HEALTH,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RaiderState {
    #[default]
    Idle,
    Chase,
    Attack,
    Stagger,
    Dead,
}

#[derive(Resource, Debug)]
pub struct Raider {
    pub position: Position,
    pub health: u16,
    pub state: RaiderState,
    pub attack_timer: f32,
}

impl Default for Raider {
    fn default() -> Self {
        Self {
            // Raider guards the northern entrance.
            position: Position::from_world(0.0, 55.0),
            health: RAIDER_MAX_HEALTH,
            state: RaiderState::Idle,
            attack_timer: 0.0,
        }
    }
}

pub(super) fn detect_hero(mut raider: ResMut<Raider>, party: Res<Retinue>) {
    let (raider_x, raider_y) = raider.position.world();
    let (hero_x, hero_y) = party.into_inner().leader.world();

    let dx = hero_x - raider_x;
    let dy = hero_y - raider_y;
    let distance_squared = dx * dx + dy * dy;

    let previous_state = raider.state;
    let next = next_state(previous_state, raider.health, distance_squared);

    if next == RaiderState::Attack && previous_state != RaiderState::Attack {
        raider.attack_timer = RAIDER_WINDUP_SECONDS;
    } else if next != RaiderState::Attack {
        raider.attack_timer = 0.0;
    }

    raider.state = next;
}

pub(super) fn chase_hero(
    mut raider: ResMut<Raider>,
    party: Res<Retinue>,
    time: Res<bevy_time::Time<bevy_time::Fixed>>,
) {
    if raider.state != RaiderState::Chase {
        return;
    }

    let (raider_x, raider_y) = raider.position.world();
    let (hero_x, hero_y) = party.into_inner().leader.world();

    let dx = hero_x - raider_x;
    let dy = hero_y - raider_y;
    let distance = (dx * dx + dy * dy).sqrt();

    if distance <= RAIDER_STOP_DISTANCE || distance == 0.0 {
        return;
    }

    let step = RAIDER_SPEED * time.into_inner().delta_secs();
    let step = step.min(distance - RAIDER_STOP_DISTANCE);

    let next_x = raider_x + dx / distance * step;
    let next_y = raider_y + dy / distance * step;

    raider
        .position
        .walk_to(Position::from_world(next_x, next_y));
}

pub(super) fn attack_raider(
    mut attack: ResMut<HeroAttack>,
    party: Res<Retinue>,
    mut raider: ResMut<Raider>,
    time: Res<bevy_time::Time<bevy_time::Fixed>>,
) {
    attack.cooldown = (attack.cooldown - time.into_inner().delta_secs()).max(0.0);

    let Some(target) = attack.target.take() else {
        return;
    };

    if attack.cooldown > 0.0 || raider.health == 0 {
        return;
    }

    attack.cooldown = HERO_ATTACK_INTERVAL;

    let (hero_x, hero_y) = party.into_inner().leader.world();
    let (raider_x, raider_y) = raider.position.world();
    let (target_x, target_y) = target.world();

    let aim_x = target_x - hero_x;
    let aim_y = target_y - hero_y;

    let enemy_x = raider_x - hero_x;
    let enemy_y = raider_y - hero_y;

    let aim_length = (aim_x * aim_x + aim_y * aim_y).sqrt();
    let enemy_length = (enemy_x * enemy_x + enemy_y * enemy_y).sqrt();

    if aim_length == 0.0 || enemy_length > HERO_ATTACK_RANGE {
        return;
    }

    let dot = (aim_x * enemy_x + aim_y * enemy_y) / (aim_length * enemy_length);

    if dot < HERO_ATTACK_ARC_DOT {
        return;
    }

    raider.health = raider.health.saturating_sub(HERO_ATTACK_DAMAGE);

    if raider.health == 0 {
        raider.state = RaiderState::Dead;
        raider.attack_timer = 0.0;
    }
}

pub(super) fn attack_hero(
    mut raider: ResMut<Raider>,
    mut hero: ResMut<Hero>,
    time: Res<bevy_time::Time<bevy_time::Fixed>>,
) {
    if raider.state != RaiderState::Attack || hero.health == 0 {
        return;
    }

    attack_step(&mut raider, &mut hero, time.into_inner().delta_secs());
}

fn attack_step(raider: &mut Raider, hero: &mut Hero, delta_secs: f32) {
    if raider.state != RaiderState::Attack || hero.health == 0 {
        return;
    }

    raider.attack_timer -= delta_secs;

    if raider.attack_timer <= 0.0 {
        hero.health = hero.health.saturating_sub(RAIDER_ATTACK_DAMAGE);
        raider.attack_timer = RAIDER_ATTACK_INTERVAL;
    }
}

fn next_state(current: RaiderState, health: u16, distance_squared: f32) -> RaiderState {
    if health == 0 {
        return RaiderState::Dead;
    }

    match current {
        RaiderState::Idle => {
            if distance_squared <= RAIDER_DETECTION_RADIUS * RAIDER_DETECTION_RADIUS {
                RaiderState::Chase
            } else {
                RaiderState::Idle
            }
        }
        RaiderState::Chase => {
            if distance_squared <= RAIDER_ATTACK_RANGE * RAIDER_ATTACK_RANGE {
                RaiderState::Attack
            } else {
                RaiderState::Chase
            }
        }
        RaiderState::Attack => {
            if distance_squared > RAIDER_ATTACK_RELEASE_RANGE * RAIDER_ATTACK_RELEASE_RANGE {
                RaiderState::Chase
            } else {
                RaiderState::Attack
            }
        }
        RaiderState::Stagger => RaiderState::Stagger,
        RaiderState::Dead => RaiderState::Dead,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aimed_strike_hits_once_during_cooldown() {
        use bevy_app::{App, FixedUpdate};

        let mut app = App::new();
        app.add_plugins(crate::SimulationPlugin::default());
        let world = app.world_mut();
        let target = Position::from_world(0.0, -22.0);
        world.resource_mut::<Raider>().position = target;
        for _ in 0..2 {
            world.resource_mut::<HeroAttack>().target = Some(target);
            world.run_schedule(FixedUpdate);
            assert_eq!(
                world.resource::<Raider>().health,
                RAIDER_MAX_HEALTH - HERO_ATTACK_DAMAGE
            );
        }
    }

    #[test]
    fn chasing_raider_stops_at_the_west_ridge() {
        use bevy_app::{App, FixedUpdate};
        use bevy_time::{Fixed, Time};

        let mut app = App::new();
        app.add_plugins(crate::SimulationPlugin::default());
        let world = app.world_mut();
        world.resource_mut::<Raider>().position = Position::from_world(-50.0, 40.0);
        world.resource_mut::<Retinue>().leader = Position::from_world(-50.0, -20.0);
        let mut clock = world.resource_mut::<Time<Fixed>>();
        let step = clock.timestep();
        clock.advance_by(step);

        for _ in 0..180 {
            world.run_schedule(FixedUpdate);
        }

        let raider = world.resource::<Raider>();
        assert_eq!(raider.state, RaiderState::Chase);
        let (_, y) = raider.position.world();
        assert!(y > 25.0 && y < 28.0, "raider stopped at y={y}");
    }

    #[test]
    fn raider_starts_alive_at_guard_position() {
        let raider = Raider::default();

        assert_eq!(raider.health, 100);
        assert_eq!(raider.state, RaiderState::Idle);
        assert_eq!(raider.position.world(), (0.0, 55.0));
    }

    #[test]
    fn raider_detects_hero_inside_detection_radius() {
        let state = next_state(RaiderState::Idle, 100, 80.0 * 80.0);

        assert_eq!(state, RaiderState::Chase);
    }

    #[test]
    fn raider_does_not_detect_hero_outside_detection_radius() {
        let state = next_state(RaiderState::Idle, 100, 100.0 * 100.0);

        assert_eq!(state, RaiderState::Idle);
    }

    #[test]
    fn dead_raider_does_not_chase() {
        let state = next_state(RaiderState::Idle, 0, 0.0);

        assert_eq!(state, RaiderState::Dead);
    }

    #[test]
    fn raider_starts_attack_when_hero_is_close() {
        let state = next_state(RaiderState::Chase, 100, 15.0 * 15.0);

        assert_eq!(state, RaiderState::Attack);
    }

    #[test]
    fn raider_keeps_attacking_until_hero_leaves_release_range() {
        let state = next_state(RaiderState::Attack, 100, 20.0 * 20.0);

        assert_eq!(state, RaiderState::Attack);
    }

    #[test]
    fn raider_resumes_chase_when_hero_moves_away() {
        let state = next_state(RaiderState::Attack, 100, 30.0 * 30.0);

        assert_eq!(state, RaiderState::Chase);
    }

    #[test]
    fn raider_stops_chasing_when_dead() {
        let state = next_state(RaiderState::Chase, 0, 10.0 * 10.0);

        assert_eq!(state, RaiderState::Dead);
    }

    #[test]
    fn hero_starts_with_full_health() {
        let hero = Hero::default();

        assert_eq!(hero.health, HERO_MAX_HEALTH);
    }

    #[test]
    fn raider_deals_damage_after_windup() {
        let mut raider = Raider::default();
        let mut hero = Hero::default();

        raider.state = RaiderState::Attack;
        raider.attack_timer = RAIDER_WINDUP_SECONDS;

        attack_step(&mut raider, &mut hero, 0.39);

        assert_eq!(hero.health, 100);

        attack_step(&mut raider, &mut hero, 0.02);

        assert_eq!(hero.health, 90);
    }

    #[test]
    fn raider_waits_before_next_attack() {
        let mut raider = Raider::default();
        let mut hero = Hero::default();

        raider.state = RaiderState::Attack;
        raider.attack_timer = 0.0;

        attack_step(&mut raider, &mut hero, 0.01);

        assert_eq!(hero.health, 90);

        attack_step(&mut raider, &mut hero, 1.19);

        assert_eq!(hero.health, 90);

        attack_step(&mut raider, &mut hero, 0.02);

        assert_eq!(hero.health, 80);
    }
}

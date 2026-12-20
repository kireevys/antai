//! Movement and objective zones in fixed-point world coordinates.
use crate::Duel;
use bevy_math::{IVec2, Vec2};

use crate::{TICKS_PER_SECOND, units::UNITS_PER_METRE};

const WALK_METRES_PER_SECOND: f32 = 3.0;
const SPRINT_METRES_PER_SECOND: f32 = 4.5;
pub struct ObstacleSprite {
    pub png: &'static [u8],
    pub top_left: (f32, f32),
    pub size: (f32, f32),
}

include!(concat!(env!("OUT_DIR"), "/clearing.rs"));

#[derive(Clone, Copy, Default)]
pub struct HeroInput {
    pub attack_target: Option<Position>,
    pub horizontal: f32,
    pub vertical: f32,
    pub sprinting: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    x: i32,
    y: i32,
}

impl Position {
    /// Creates a world position from metres.
    #[must_use]
    pub fn from_metres(x: f32, y: f32) -> Self {
        let units = (Vec2::new(x, y) * f32::from(UNITS_PER_METRE))
            .round()
            .as_ivec2();
        Self {
            x: units.x,
            y: units.y,
        }
    }

    #[must_use]
    pub fn metres(self) -> (f32, f32) {
        (IVec2::new(self.x, self.y).as_vec2() / f32::from(UNITS_PER_METRE)).into()
    }

    pub(super) fn offset_to(self, other: Self) -> Vec2 {
        let delta = IVec2::new(other.x - self.x, other.y - self.y);
        delta.as_vec2() / f32::from(UNITS_PER_METRE)
    }

    pub(super) fn sees(self, other: Self) -> bool {
        !ROCKS.iter().any(|&[left, right, bottom, top]| {
            let mut enter = 0.0_f64;
            let mut leave = 1.0_f64;
            for (start, end, low, high) in [
                (self.x, other.x, left, right),
                (self.y, other.y, bottom, top),
            ] {
                if start == end {
                    if !(low..=high).contains(&start) {
                        return false;
                    }
                } else {
                    let delta = f64::from(end) - f64::from(start);
                    let a = (f64::from(low) - f64::from(start)) / delta;
                    let b = (f64::from(high) - f64::from(start)) / delta;
                    enter = enter.max(a.min(b));
                    leave = leave.min(a.max(b));
                }
            }
            enter <= leave
        })
    }

    pub(super) fn walk_to(&mut self, next: Self) {
        self.walk(next.x - self.x, next.y - self.y);
    }

    fn walk(&mut self, dx: i32, dy: i32) {
        let open = |x, y| {
            let [left, right, bottom, top] = BOUNDS;
            (left..=right).contains(&x)
                && (bottom..=top).contains(&y)
                && !ROCKS
                    .iter()
                    .any(|&[l, r, b, t]| (l..=r).contains(&x) && (b..=t).contains(&y))
        };
        if open(self.x + dx, self.y) {
            self.x += dx;
        }
        if open(self.x, self.y + dy) {
            self.y += dy;
        }
    }
}

impl Position {
    pub(super) fn start() -> Self {
        Self {
            x: START[0].midpoint(START[1]),
            y: START[2].midpoint(START[3]),
        }
    }
}

pub(super) fn march(input: HeroInput, duel: &mut Duel) {
    if duel.hero.is_dead() {
        return;
    }

    let dx = if input.horizontal > 0.0 {
        1
    } else if input.horizontal < 0.0 {
        -1
    } else {
        0
    };
    let dy = if input.vertical > 0.0 {
        1
    } else if input.vertical < 0.0 {
        -1
    } else {
        0
    };

    let metres_per_second = if input.sprinting {
        SPRINT_METRES_PER_SECOND
    } else {
        WALK_METRES_PER_SECOND
    };
    let units_per_tick =
        metres_per_second * f32::from(UNITS_PER_METRE) / f32::from(TICKS_PER_SECOND);
    let direction = IVec2::new(dx, dy);
    let diagonal_factor = if dx != 0 && dy != 0 { 0.75 } else { 1.0 };
    let step = (direction.as_vec2() * units_per_tick * diagonal_factor).as_ivec2();
    duel.hero.position.walk(step.x, step.y);
    let [left, right, bottom, top] = FINISH;
    let position = duel.hero.position;
    duel.level_complete |=
        (left..=right).contains(&position.x) && (bottom..=top).contains(&position.y);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Simulation;

    #[test]
    fn leader_enters_finish() {
        let mut sim = Simulation::default();
        assert!(!sim.duel.level_complete);
        sim.duel.hero.position = Position {
            x: FINISH[0].midpoint(FINISH[1]),
            y: FINISH[2].midpoint(FINISH[3]),
        };
        sim.step(HeroInput::default());
        assert!(sim.duel.level_complete);
    }

    #[test]
    fn obstacle_blocks_sight_and_movement() {
        let approach_step = i32::from(UNITS_PER_METRE) / 20;
        let mut sim = Simulation::default();
        let &[left, right, _, top] = ROCKS.first().unwrap();
        let x = left.midpoint(right);
        let duel = &mut sim.duel;
        duel.raider.position = Position {
            x,
            y: top + 8 * approach_step,
        };
        duel.hero.position = Position {
            x,
            y: top - 48 * approach_step,
        };
        let start = duel.raider.position;
        assert!(!start.sees(duel.hero.position));
        for _ in 0..180 {
            sim.step(HeroInput::default());
        }
        assert_eq!(sim.duel.raider.position, start);
        assert_eq!(sim.duel.raider_behavior(), crate::RaiderBehavior::Idle);
        let mut walker = start;
        for _ in 0..180 {
            walker.walk(0, -approach_step);
        }
        assert!((top + 1..=top + approach_step).contains(&walker.y));
    }
}

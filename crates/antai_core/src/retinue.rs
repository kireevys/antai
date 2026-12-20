//! Positions are in quarter-pixels. All seven slots have stable identities.
use bevy_ecs::prelude::*;
use bevy_math::{IVec2, Vec2};

pub const GUARD_SLOTS: [u8; 6] = [0, 1, 2, 3, 4, 5];
pub const GUARDS: usize = GUARD_SLOTS.len();
const QUARTERS_PER_PIXEL: u8 = 4;
const UNIT: i32 = QUARTERS_PER_PIXEL as i32;
pub struct ObstacleSprite {
    pub png: &'static [u8],
    pub top_left: (f32, f32),
    pub size: (f32, f32),
}

include!(concat!(env!("OUT_DIR"), "/clearing.rs"));

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Formation {
    #[default]
    Line,
    Circle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SquadMovement {
    #[default]
    Follow,
    Hold,
    MoveTo,
}

#[derive(Resource, Default)]
pub struct HeroInput {
    pub horizontal: f32,
    pub vertical: f32,
    pub sprinting: bool,
}

#[derive(Resource, Default)]
pub struct SquadOrders {
    pub movement: SquadMovement,
    pub formation: Formation,
    pub destination: Option<Position>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    x: i32,
    y: i32,
}

impl Position {
    /// Creates a world position from pixel coordinates.
    #[must_use]
    pub fn from_world(x: f32, y: f32) -> Self {
        let quarters = (Vec2::new(x, y) * f32::from(QUARTERS_PER_PIXEL))
            .round()
            .as_ivec2();
        Self {
            x: quarters.x,
            y: quarters.y,
        }
    }

    fn pixels(x: i32, y: i32) -> Self {
        Self {
            x: x * UNIT,
            y: y * UNIT,
        }
    }

    #[must_use]
    pub fn world(self) -> (f32, f32) {
        (IVec2::new(self.x, self.y).as_vec2() / f32::from(QUARTERS_PER_PIXEL)).into()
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

impl Formation {
    fn slot(self, leader: Position, i: u8) -> Position {
        let slot = usize::from(i);
        let i = i32::from(i);
        let (x, y) = match self {
            Self::Line => ((2 * i - 5) * 7, -13),
            Self::Circle => {
                const OFFSETS: [(i32, i32); 6] =
                    [(-12, 0), (-6, 10), (6, 10), (12, 0), (6, -10), (-6, -10)];
                OFFSETS.get(slot).copied().unwrap_or_default()
            }
        };
        Position {
            x: leader.x + x * UNIT,
            y: leader.y + y * UNIT,
        }
    }
}

#[derive(Resource)]
pub struct Retinue {
    pub leader: Position,
    pub guards: [Position; GUARDS],
    pub assembled: bool,
}

impl Default for Retinue {
    fn default() -> Self {
        let leader = Position::pixels(0, -42);
        Self {
            leader,
            guards: GUARD_SLOTS.map(|i| Formation::Line.slot(leader, i)),
            assembled: false,
        }
    }
}

pub(super) fn march(
    input: Res<HeroInput>,
    mut orders: ResMut<SquadOrders>,
    mut party: ResMut<Retinue>,
) {
    let input = input.into_inner();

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

    let speed = if input.sprinting { 6 } else { 4 };
    let speed = if dx != 0 && dy != 0 {
        speed * 3 / 4
    } else {
        speed
    };

    // Герой двигается независимо от приказов дружине.
    party.leader.walk(dx * speed, dy * speed);

    let destination = orders.destination;
    let formation = orders.formation;

    let anchor = match orders.movement {
        SquadMovement::Follow => Some(party.leader),
        SquadMovement::Hold | SquadMovement::MoveTo => destination,
    };

    if let Some(anchor) = anchor {
        for (i, guard) in GUARD_SLOTS.into_iter().zip(&mut party.guards) {
            let target = formation.slot(anchor, i);

            guard.walk(
                (target.x - guard.x).clamp(-5, 5),
                (target.y - guard.y).clamp(-5, 5),
            );
        }

        // Когда все бойцы достигли своих мест, приказ MoveTo завершается.
        if orders.movement == SquadMovement::MoveTo {
            let arrived = GUARD_SLOTS
                .into_iter()
                .zip(&party.guards)
                .all(|(i, guard)| {
                    let target = formation.slot(anchor, i);

                    (target.x - guard.x).abs() <= 5 && (target.y - guard.y).abs() <= 5
                });

            if arrived {
                orders.movement = SquadMovement::Hold;
            }
        }
    }

    party.assembled |=
        party.leader.y > 32 * UNIT && party.guards.iter().all(|guard| guard.y > 32 * UNIT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SimulationPlugin;
    use bevy_app::{App, FixedUpdate};

    #[test]
    fn line_stalls_at_the_rocks_and_circle_can_rally_beyond_them() {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin::default());
        app.world_mut().resource_mut::<HeroInput>().vertical = 1.0;
        for _ in 0..90 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        assert!(!app.world().resource::<Retinue>().assembled);
        app.world_mut().resource_mut::<SquadOrders>().formation = Formation::Circle;
        for _ in 0..180 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        assert!(app.world().resource::<Retinue>().assembled);
    }
}

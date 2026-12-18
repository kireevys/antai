//! Positions are in quarter-pixels. All seven slots have stable identities.
use bevy_ecs::prelude::*;

pub const GUARD_SLOTS: [u8; 6] = [0, 1, 2, 3, 4, 5];
pub const GUARDS: usize = GUARD_SLOTS.len();
const UNIT: i32 = 4;
// Two rock shelves, in world pixels: (left, right, bottom, top).
pub const ROCKS: [(i32, i32, i32, i32); 2] = [(-117, -14, 3, 25), (14, 106, 3, 25)];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Formation {
    #[default]
    Line,
    Column,
}

#[derive(Resource, Default)]
pub struct Orders {
    pub horizontal: i8,
    pub vertical: i8,
    pub formation: Formation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    x: i32,
    y: i32,
}

impl Position {
    fn pixels(x: i32, y: i32) -> Self {
        Self {
            x: x * UNIT,
            y: y * UNIT,
        }
    }

    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "world bounds keep quarter-pixels below 2^24"
    )]
    pub fn world(self) -> (f32, f32) {
        (self.x as f32 / UNIT as f32, self.y as f32 / UNIT as f32)
    }

    fn walk(&mut self, dx: i32, dy: i32) {
        let open = |x, y| {
            (-187 * UNIT..=187 * UNIT).contains(&x)
                && (-99 * UNIT..=108 * UNIT).contains(&y)
                && !ROCKS.iter().any(|&(l, r, b, t)| {
                    x >= (l - 3) * UNIT
                        && x <= (r + 3) * UNIT
                        && y >= (b - 2) * UNIT
                        && y <= (t + 2) * UNIT
                })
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
        let i = i32::from(i);
        let (x, y) = match self {
            Self::Line => ((2 * i - 5) * 7, -13),
            Self::Column => (0, -(i + 1) * 12),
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

pub(super) fn march(orders: Res<Orders>, mut party: ResMut<Retinue>) {
    let orders = orders.into_inner();
    let dx = i32::from(orders.horizontal.signum());
    let dy = i32::from(orders.vertical.signum());
    let speed = if dx != 0 && dy != 0 { 3 } else { 4 };
    party.leader.walk(dx * speed, dy * speed);
    let leader = party.leader;
    for (i, guard) in GUARD_SLOTS.into_iter().zip(&mut party.guards) {
        let target = orders.formation.slot(leader, i);
        guard.walk(
            (target.x - guard.x).clamp(-5, 5),
            (target.y - guard.y).clamp(-5, 5),
        );
    }
    party.assembled |= leader.y > 32 * UNIT && party.guards.iter().all(|guard| guard.y > 32 * UNIT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SimulationPlugin;
    use bevy_app::{App, FixedUpdate};

    #[test]
    fn line_stalls_at_the_rocks_and_column_can_rally_beyond_them() {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin::default());
        app.world_mut().resource_mut::<Orders>().vertical = 1;
        for _ in 0..180 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        assert!(!app.world().resource::<Retinue>().assembled);
        app.world_mut().resource_mut::<Orders>().formation = Formation::Column;
        for _ in 0..180 {
            app.world_mut().run_schedule(FixedUpdate);
        }
        assert!(app.world().resource::<Retinue>().assembled);
    }
}

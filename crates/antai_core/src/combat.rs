//! Shared combat transitions. A fixed tick collects both strikes before resolving damage.
use crate::Position;
use bevy_math::Vec2;
use std::num::NonZeroU16;

pub const MAX_HEALTH: u16 = 100;

#[derive(Clone, Copy)]
pub struct Weapon {
    pub strike: Strike,
    pub name: &'static str,
}

#[derive(Clone, Copy)]
pub struct Strike {
    pub damage: u16,
    pub range_metres: f32,
    pub arc_dot: f32,
    windup: u16,
    recovery: u16,
}

const UNARMED: Strike = Strike {
    damage: 25,
    range_metres: 1.4,
    arc_dot: 0.5,
    windup: 18,
    recovery: 27,
};
#[derive(Clone, Copy)]
pub struct Armor {
    pub name: &'static str,
    pub protection: u16,
}

#[derive(Clone, Copy)]
pub struct Equipment {
    pub weapon: Option<Weapon>,
    pub armor: Armor,
}

impl Equipment {
    #[must_use]
    pub fn strike(self) -> Strike {
        self.weapon.map_or(UNARMED, |weapon| weapon.strike)
    }
}

const STARTING_EQUIPMENT: Equipment = Equipment {
    weapon: None,
    armor: Armor {
        name: "Gambeson",
        protection: 3,
    },
};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    Ready,
    Windup { direction: Vec2, ticks: u16 },
    Recovery(u16),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Alive { hp: NonZeroU16, phase: Phase },
    Dead,
}

#[derive(Clone, Copy)]
enum Event {
    Request(Vec2),
    Tick,
    Hit(u16),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Outcome {
    None,
    Strike(Vec2),
    Damage(u16),
}

impl State {
    fn transition(self, event: Event, strike: Strike, armor: u16) -> (Self, Outcome) {
        let Self::Alive { hp, phase } = self else {
            return (Self::Dead, Outcome::None);
        };
        let (phase, effect) = match (event, phase) {
            (Event::Hit(raw), _) => {
                let lost = raw.saturating_sub(armor).min(hp.get());
                let state = NonZeroU16::new(hp.get() - lost)
                    .map_or(Self::Dead, |hp| Self::Alive { hp, phase });
                return (state, Outcome::Damage(lost));
            }
            (Event::Request(direction), Phase::Ready) => (
                Phase::Windup {
                    direction,
                    ticks: strike.windup,
                },
                Outcome::None,
            ),
            (
                Event::Tick,
                Phase::Windup {
                    direction,
                    ticks: 1,
                },
            ) => (Phase::Recovery(strike.recovery), Outcome::Strike(direction)),
            (Event::Tick, Phase::Windup { direction, ticks }) => (
                Phase::Windup {
                    direction,
                    ticks: ticks - 1,
                },
                Outcome::None,
            ),
            (Event::Tick, Phase::Recovery(1)) => (Phase::Ready, Outcome::None),
            (Event::Tick, Phase::Recovery(ticks)) => (Phase::Recovery(ticks - 1), Outcome::None),
            (Event::Tick, Phase::Ready)
            | (Event::Request(_), Phase::Windup { .. } | Phase::Recovery(_)) => {
                (phase, Outcome::None)
            }
        };
        (Self::Alive { hp, phase }, effect)
    }
}

pub struct Fighter {
    pub position: Position,
    pub equipment: Equipment,
    state: State,
}

impl Fighter {
    fn new(position: Position) -> Self {
        Self {
            position,
            equipment: STARTING_EQUIPMENT,
            state: State::Alive {
                hp: NonZeroU16::new(MAX_HEALTH).unwrap_or(NonZeroU16::MIN),
                phase: Phase::Ready,
            },
        }
    }

    fn receive(&mut self, event: Event) -> Outcome {
        let (state, outcome) = self.state.transition(
            event,
            self.equipment.strike(),
            self.equipment.armor.protection,
        );
        self.state = state;
        outcome
    }

    #[must_use]
    pub fn is_dead(&self) -> bool {
        self.state == State::Dead
    }

    #[must_use]
    pub fn windup_direction(&self) -> Option<Vec2> {
        match self.state {
            State::Alive {
                phase: Phase::Windup { direction, .. },
                ..
            } => Some(direction),
            State::Alive {
                phase: Phase::Ready | Phase::Recovery(_),
                ..
            }
            | State::Dead => None,
        }
    }

    #[must_use]
    pub fn status(&self) -> CombatStatus {
        match self.state {
            State::Alive {
                phase: Phase::Ready,
                ..
            } => CombatStatus::Ready,
            State::Alive {
                phase: Phase::Windup { .. },
                ..
            } => CombatStatus::Windup,
            State::Alive {
                phase: Phase::Recovery(_),
                ..
            } => CombatStatus::Recovery,
            State::Dead => CombatStatus::Dead,
        }
    }

    #[must_use]
    pub fn health(&self) -> u16 {
        match self.state {
            State::Alive { hp, .. } => hp.get(),
            State::Dead => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatStatus {
    Ready,
    Windup,
    Recovery,
    Dead,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combatant {
    Hero,
    Raider,
}

pub enum CombatFeedback {
    Swing {
        attacker: Combatant,
        origin: Position,
        direction: Vec2,
    },
    Damage {
        attacker: Combatant,
        recipient: Combatant,
        position: Position,
        amount: u16,
    },
}

const DETECTION_RADIUS_METRES: f32 = 3.0;
const PURSUIT_RADIUS_METRES: f32 = 4.5;
const CHASE_METRES_PER_SECOND: f32 = 1.75;
const DETECTION_TICKS: u16 = 75;
const SEARCH_TICKS: u16 = 90;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RaiderBehavior {
    Idle,
    Detecting { watched: u16 },
    Pursuing { last_seen: Position },
    Searching { last_seen: Position, remaining: u16 },
}

impl RaiderBehavior {
    #[must_use]
    pub fn alert_progress(self) -> Option<f32> {
        match self {
            Self::Detecting { watched } => Some(f32::from(watched) / f32::from(DETECTION_TICKS)),
            Self::Pursuing { .. } => Some(1.0),
            Self::Searching { remaining, .. } => {
                Some(f32::from(remaining) / f32::from(SEARCH_TICKS))
            }
            Self::Idle => None,
        }
    }

    fn observe(self, visible: Option<Position>) -> Self {
        match (self, visible) {
            (Self::Pursuing { .. }, Some(last_seen)) => Self::Pursuing { last_seen },
            (Self::Pursuing { last_seen }, None) => Self::Searching {
                last_seen,
                remaining: SEARCH_TICKS,
            },
            (Self::Detecting { watched }, Some(last_seen)) if watched + 1 >= DETECTION_TICKS => {
                Self::Pursuing { last_seen }
            }
            (Self::Detecting { watched }, Some(_)) => Self::Detecting {
                watched: watched + 1,
            },
            (Self::Idle | Self::Searching { .. }, Some(_)) => Self::Detecting { watched: 1 },
            (
                Self::Searching {
                    last_seen,
                    remaining,
                },
                None,
            ) if remaining > 1 => Self::Searching {
                last_seen,
                remaining: remaining - 1,
            },
            (Self::Idle | Self::Detecting { .. } | Self::Searching { .. }, None) => Self::Idle,
        }
    }
}

pub struct Duel {
    pub hero: Fighter,
    pub raider: Fighter,
    pub level_complete: bool,
    behavior: RaiderBehavior,
}

impl Default for Duel {
    fn default() -> Self {
        Self {
            hero: Fighter::new(Position::start()),
            raider: Fighter::new(Position::from_metres(0.0, 2.5)),
            level_complete: false,
            behavior: RaiderBehavior::Idle,
        }
    }
}

impl Duel {
    #[must_use]
    pub fn raider_behavior(&self) -> RaiderBehavior {
        self.behavior
    }

    fn raider_decision(&mut self) {
        if self.hero.is_dead() || self.raider.is_dead() {
            self.behavior = RaiderBehavior::Idle;
            return;
        }
        let origin = self.raider.position;
        let target = self.hero.position;
        let radius = if matches!(self.behavior, RaiderBehavior::Pursuing { .. }) {
            PURSUIT_RADIUS_METRES
        } else {
            DETECTION_RADIUS_METRES
        };
        let visible =
            origin.offset_to(target).length_squared() <= radius * radius && origin.sees(target);
        self.behavior = self.behavior.observe(visible.then_some(target));
        let destination = match self.behavior {
            RaiderBehavior::Idle | RaiderBehavior::Detecting { .. } => return,
            RaiderBehavior::Pursuing { last_seen } => {
                let delta = origin.offset_to(last_seen);
                if delta.length_squared() <= self.raider.equipment.strike().range_metres.powi(2) {
                    self.raider
                        .receive(Event::Request(delta.try_normalize().unwrap_or(Vec2::Y)));
                    return;
                }
                last_seen
            }
            RaiderBehavior::Searching { last_seen, .. } => last_seen,
        };
        let delta = origin
            .offset_to(destination)
            .clamp_length_max(CHASE_METRES_PER_SECOND / f32::from(crate::TICKS_PER_SECOND));
        let next = Vec2::from(origin.metres()) + delta;
        self.raider
            .position
            .walk_to(Position::from_metres(next.x, next.y));
    }

    fn resolve(&mut self, mut emit: impl FnMut(CombatFeedback)) {
        let hero = self.hero.receive(Event::Tick);
        let raider = self.raider.receive(Event::Tick);
        for (actor, outcome) in [(Combatant::Hero, hero), (Combatant::Raider, raider)] {
            let Outcome::Strike(direction) = outcome else {
                continue;
            };
            let (source, target, recipient) = match actor {
                Combatant::Hero => (&self.hero, &mut self.raider, Combatant::Raider),
                Combatant::Raider => (&self.raider, &mut self.hero, Combatant::Hero),
            };
            emit(CombatFeedback::Swing {
                attacker: actor,
                origin: source.position,
                direction,
            });
            let delta = source.position.offset_to(target.position);
            let distance = delta.length();
            let strike = source.equipment.strike();
            if distance <= strike.range_metres
                && direction.dot(delta) >= strike.arc_dot * distance
                && source.position.sees(target.position)
                && let Outcome::Damage(amount) = target.receive(Event::Hit(strike.damage))
            {
                emit(CombatFeedback::Damage {
                    attacker: actor,
                    recipient,
                    position: target.position,
                    amount,
                });
            }
        }
    }
}

pub(super) fn fight(duel: &mut Duel, attack_target: Option<Position>) -> Vec<CombatFeedback> {
    if let Some(target) = attack_target
        && let Some(direction) = duel.hero.position.offset_to(target).try_normalize()
    {
        duel.hero.receive(Event::Request(direction));
    }
    duel.raider_decision();
    let mut events = Vec::new();
    duel.resolve(|event| events.push(event));
    events
}

#[cfg(test)]
mod tests;

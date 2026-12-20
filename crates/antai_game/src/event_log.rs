//! Recent simulation events for the in-game journal.
use antai_core::{CombatFeedback, Combatant, RaiderBehavior, Simulation};
use bevy::{prelude::*, text::FontSize};
use std::collections::VecDeque;
use std::fmt::Write;

const VISIBLE_ENTRIES: usize = 8;

#[derive(Resource, Default)]
pub(super) struct EventLog(VecDeque<(u64, String)>);

impl EventLog {
    fn push(&mut self, tick: u64, message: String) {
        if self.0.len() == VISIBLE_ENTRIES {
            self.0.pop_front();
        }
        self.0.push_back((tick, message));
    }

    pub(super) fn record(
        mut log: ResMut<Self>,
        sim: &Simulation,
        before: RaiderBehavior,
        was_complete: bool,
        events: &[CombatFeedback],
    ) {
        let behavior = sim.duel.raider_behavior();
        if !sim.duel.hero.is_dead()
            && !sim.duel.raider.is_dead()
            && std::mem::discriminant(&before) != std::mem::discriminant(&behavior)
        {
            let message = match behavior {
                RaiderBehavior::Idle => "Raider: idle",
                RaiderBehavior::Detecting { .. } => "Raider: noticing hero",
                RaiderBehavior::Pursuing { .. } => "Raider: chasing hero",
                RaiderBehavior::Searching { .. } => "Raider lost sight: searching",
            };
            log.push(sim.tick, message.to_owned());
        }
        for event in events {
            let message = match event {
                CombatFeedback::Swing { attacker, .. } => format!("{} swings", name(*attacker)),
                CombatFeedback::Damage {
                    attacker,
                    recipient,
                    amount: 0,
                    ..
                } => format!("{} blocks {}", name(*recipient), name(*attacker)),
                CombatFeedback::Damage {
                    attacker,
                    recipient,
                    amount,
                    ..
                } => format!(
                    "{} hits {}: -{amount} HP",
                    name(*attacker),
                    name(*recipient)
                ),
            };
            log.push(sim.tick, message);
        }
        if sim.duel.level_complete && !was_complete {
            log.push(sim.tick, "Level complete".to_owned());
        }
    }
}

fn name(actor: Combatant) -> &'static str {
    match actor {
        Combatant::Hero => "Hero",
        Combatant::Raider => "Raider",
    }
}

#[derive(Component)]
struct LogPanel;

pub(super) struct EventLogPlugin;

impl Plugin for EventLogPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup).add_systems(Update, refresh);
    }
}

fn setup(mut commands: Commands) {
    commands.spawn((
        LogPanel,
        Text::new("Event log"),
        TextFont {
            font_size: FontSize::Px(12.0),
            ..default()
        },
        TextColor(Color::srgb_u8(238, 221, 177)),
        BackgroundColor(Color::srgba_u8(13, 17, 24, 225)),
        Node {
            position_type: PositionType::Absolute,
            left: px(12),
            top: px(66),
            max_width: percent(40),
            padding: UiRect::axes(px(10), px(6)),
            ..default()
        },
    ));
}

fn refresh(log: Res<EventLog>, mut panel: Single<&mut Text, With<LogPanel>>) {
    if log.is_changed() {
        let mut text = String::from("Event log");
        for (tick, message) in &log.into_inner().0 {
            let _ = write!(text, "\n#{tick}  {message}");
        }
        panel.0 = text;
    }
}

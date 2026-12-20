//! Bevy owns frame timing, buffered input and delivery of core events to the UI.
use crate::event_log::EventLog;
use antai_core::{CombatFeedback, HeroInput, Simulation, TICKS_PER_SECOND};
use bevy::prelude::*;

#[derive(Resource, Default)]
pub(super) struct Session(pub Simulation);

#[derive(Resource, Default)]
pub(super) struct PlayerInput(pub HeroInput);

#[derive(Message)]
pub(super) struct CombatMessage(pub CombatFeedback);

pub(super) struct SimulationPlugin;

impl Plugin for SimulationPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<EventLog>()
            .insert_resource(Time::<Fixed>::from_hz(f64::from(TICKS_PER_SECOND)))
            .init_resource::<Session>()
            .init_resource::<PlayerInput>()
            .add_message::<CombatMessage>()
            .add_systems(FixedUpdate, fixed_step);
    }
}

fn fixed_step(
    mut session: ResMut<Session>,
    mut input: ResMut<PlayerInput>,
    mut events: MessageWriter<CombatMessage>,
    log: ResMut<EventLog>,
) {
    let command = input.0;
    input.0.attack_target = None;
    let before = session.0.duel.raider_behavior();
    let was_complete = session.0.duel.level_complete;
    let feedback = session.0.step(command);
    EventLog::record(log, &session.0, before, was_complete, &feedback);
    for event in feedback {
        events.write(CombatMessage(event));
    }
}

pub(super) fn restart_level(world: &mut World) {
    let seed = world.resource::<Session>().0.seed;
    world.insert_resource(Session(Simulation::new(seed)));
    world.insert_resource(PlayerInput::default());
    world.insert_resource(EventLog::default());
    world.resource_mut::<Messages<CombatMessage>>().clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_steps_consume_attack_once_and_preserve_held_input() {
        let mut app = App::new();
        app.add_plugins(SimulationPlugin);
        app.update();
        assert_eq!(app.world().resource::<Session>().0.tick, 0);
        let input = &mut app.world_mut().resource_mut::<PlayerInput>().0;
        input.horizontal = 1.;
        input.attack_target = Some(antai_core::Position::from_metres(0., 0.));
        app.world_mut().run_schedule(FixedUpdate);
        let input = app.world().resource::<PlayerInput>().0;
        assert!(input.attack_target.is_none());
        assert!(input.horizontal > 0.);
        app.world_mut().run_schedule(FixedUpdate);
        assert_eq!(app.world().resource::<Session>().0.tick, 2);
    }
}

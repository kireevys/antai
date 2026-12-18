use bevy::{
    diagnostic::{
        Diagnostic, DiagnosticsStore, EntityCountDiagnosticsPlugin, FrameTimeDiagnosticsPlugin,
    },
    prelude::*,
};
use bevy_brp_extras::BrpExtrasPlugin;

pub(super) struct DevelopmentPlugin;

impl Plugin for DevelopmentPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            EntityCountDiagnosticsPlugin::default(),
            BrpExtrasPlugin::default(),
        ))
        .add_systems(Startup, spawn_overlay)
        .add_systems(Update, refresh_overlay);
    }
}

#[derive(Component)]
struct Overlay;

fn spawn_overlay(mut commands: Commands) {
    commands.spawn((
        Overlay,
        Text::new("FPS …   Entities …"),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            right: px(16),
            ..default()
        },
    ));
}

fn refresh_overlay(diagnostics: Res<DiagnosticsStore>, mut text: Single<&mut Text, With<Overlay>>) {
    let diagnostics = diagnostics.into_inner();
    let fps = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(Diagnostic::smoothed);
    let entities = diagnostics
        .get(&EntityCountDiagnosticsPlugin::ENTITY_COUNT)
        .and_then(Diagnostic::value);
    if let (Some(fps), Some(entities)) = (fps, entities) {
        let label = format!("FPS {fps:.0}   Entities {entities:.0}");
        if text.0 != label {
            text.0 = label;
        }
    }
}

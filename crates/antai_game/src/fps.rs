use bevy::{
    diagnostic::{
        Diagnostic, DiagnosticsStore, EntityCountDiagnosticsPlugin, FrameTimeDiagnosticsPlugin,
    },
    prelude::*,
    text::FontSize,
};

pub(super) struct FpsPlugin;

impl Plugin for FpsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_systems(Startup, spawn_overlay)
            .add_systems(Update, update_overlay);
    }
}

#[derive(Component)]
struct FpsOverlay;

fn spawn_overlay(mut commands: Commands, diagnostics: Res<DiagnosticsStore>) {
    // The desktop dev plugin also registers entity-count diagnostics.
    let visibility = if diagnostics
        .into_inner()
        .get(&EntityCountDiagnosticsPlugin::ENTITY_COUNT)
        .is_some()
    {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    commands.spawn((
        FpsOverlay,
        Name::new("FPS overlay"),
        visibility,
        Text::new("FPS …"),
        TextFont {
            font_size: FontSize::Px(12.),
            ..default()
        },
        TextColor(Color::srgb_u8(238, 221, 177)),
        BackgroundColor(Color::srgba_u8(13, 17, 24, 225)),
        Node {
            position_type: PositionType::Absolute,
            right: px(12),
            bottom: px(12),
            padding: UiRect::axes(px(8), px(6)),
            ..default()
        },
    ));
}

fn update_overlay(
    keys: Res<ButtonInput<KeyCode>>,
    diagnostics: Res<DiagnosticsStore>,
    overlay: Single<(&mut Visibility, &mut Text), With<FpsOverlay>>,
) {
    let (mut visibility, mut text) = overlay.into_inner();
    if keys.into_inner().just_pressed(KeyCode::KeyP) {
        visibility.toggle_visible_hidden();
    }
    if *visibility == Visibility::Hidden {
        return;
    }
    let diagnostics = diagnostics.into_inner();
    let Some(fps) = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(Diagnostic::smoothed)
    else {
        return;
    };
    let label = match diagnostics
        .get(&EntityCountDiagnosticsPlugin::ENTITY_COUNT)
        .and_then(Diagnostic::value)
    {
        Some(entities) => format!("FPS {fps:.0}   Entities {entities:.0}"),
        None => format!("FPS {fps:.0}"),
    };
    if text.0 != label {
        text.0 = label;
    }
}

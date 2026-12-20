use crate::map_view::{MapPixels, pixels};
use crate::simulation::{CombatMessage, Session};
use antai_core::{CombatFeedback, Combatant};
use bevy::{prelude::*, text::FontSize};

pub(super) struct CombatFeedbackPlugin;

impl Plugin for CombatFeedbackPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_reach).add_systems(
            Update,
            (
                show_feedback,
                draw_reach,
                draw_raider_windup,
                animate_swings,
                animate_damage,
            ),
        );
    }
}

#[derive(Component)]
struct DamageNumber(f32);

const SWING_SECONDS: f32 = 0.26;

#[derive(Component)]
struct Reach;

#[derive(Component)]
struct RaiderWindup;

#[derive(Component)]
struct Swing(f32);

#[derive(Resource)]
struct StrikeArt {
    sector: Handle<Mesh>,
    raider_sector: Handle<Mesh>,
    flash: Handle<ColorMaterial>,
}

fn setup_reach(
    session: Res<Session>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let duel = &session.into_inner().0.duel;
    let hero_weapon = duel.hero.equipment.strike();
    let raider_weapon = duel.raider.equipment.strike();
    let sector = meshes.add(CircularSector::new(
        pixels(hero_weapon.range_metres),
        hero_weapon.arc_dot.acos(),
    ));
    let amber = materials.add(Color::srgba(1.0, 0.78, 0.22, 0.42));
    let flash = materials.add(Color::srgba(1.0, 0.95, 0.72, 0.85));
    commands.spawn((
        Reach,
        Mesh2d(sector.clone()),
        MeshMaterial2d(amber),
        Visibility::Hidden,
    ));
    let raider_sector = meshes.add(CircularSector::new(
        pixels(raider_weapon.range_metres),
        raider_weapon.arc_dot.acos(),
    ));
    commands.spawn((
        RaiderWindup,
        Mesh2d(raider_sector.clone()),
        MeshMaterial2d(materials.add(Color::srgba(1.0, 0.18, 0.10, 0.56))),
        Visibility::Hidden,
    ));
    commands.insert_resource(StrikeArt {
        sector,
        raider_sector,
        flash,
    });
}

fn sector_transform(origin: Vec2, direction: Vec2, z: f32) -> Transform {
    Transform::from_translation(origin.extend(z)).with_rotation(Quat::from_rotation_z(
        direction.to_angle() - std::f32::consts::FRAC_PI_2,
    ))
}

fn show_feedback(
    mut messages: MessageReader<CombatMessage>,
    art: Res<StrikeArt>,
    mut commands: Commands,
) {
    let art = art.into_inner();
    for message in messages.read() {
        match &message.0 {
            CombatFeedback::Swing {
                origin,
                direction,
                attacker,
            } => {
                commands.spawn((
                    Swing(SWING_SECONDS),
                    Mesh2d(match attacker {
                        Combatant::Hero => art.sector.clone(),
                        Combatant::Raider => art.raider_sector.clone(),
                    }),
                    MeshMaterial2d(art.flash.clone()),
                    sector_transform(origin.map_pixels().into(), *direction, 6.0),
                ));
            }
            CombatFeedback::Damage {
                position,
                amount,
                recipient,
                ..
            } => {
                let (x, y) = position.map_pixels();
                let color = match recipient {
                    Combatant::Hero => Color::srgb_u8(255, 96, 92),
                    Combatant::Raider => Color::srgb_u8(255, 226, 130),
                };
                commands.spawn((
                    DamageNumber(0.7),
                    Text2d::new(if *amount == 0 {
                        "Block".to_owned()
                    } else {
                        format!("-{amount}")
                    }),
                    TextColor(color),
                    TextFont {
                        font_size: FontSize::Px(12.0),
                        ..default()
                    },
                    Transform::from_xyz(x, y + 40.0, 12.0),
                ));
            }
        }
    }
}

fn draw_reach(
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    session: Res<Session>,
    reach: Single<(&mut Transform, &mut Visibility), With<Reach>>,
) {
    let hero = &session.into_inner().0.duel.hero;
    let origin = Vec2::from(hero.position.map_pixels());
    let (camera, transform) = camera.into_inner();
    let (mut pose, mut visible) = reach.into_inner();
    let direction = hero.windup_direction().or_else(|| {
        let cursor = window.into_inner().cursor_position()?;
        let point = camera.viewport_to_world_2d(transform, cursor).ok()?;
        (point - origin).try_normalize()
    });
    if !hero.is_dead()
        && let Some(direction) = direction
    {
        *pose = sector_transform(origin, direction, 5.0);
        *visible = Visibility::Visible;
    } else {
        *visible = Visibility::Hidden;
    }
}

fn draw_raider_windup(
    session: Res<Session>,
    sector: Single<(&mut Transform, &mut Visibility), With<RaiderWindup>>,
) {
    let raider = &session.into_inner().0.duel.raider;
    let (mut pose, mut visibility) = sector.into_inner();
    if let Some(direction) = raider.windup_direction() {
        *pose = sector_transform(raider.position.map_pixels().into(), direction, 5.5);
        *visibility = Visibility::Visible;
    } else {
        *visibility = Visibility::Hidden;
    }
}

fn animate_swings(
    mut swings: Query<(Entity, &mut Swing, &mut Transform)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    let dt = time.into_inner().delta_secs();
    for (entity, mut swing, mut pose) in &mut swings {
        let progress = 1.0 - swing.0 / SWING_SECONDS;
        pose.scale = Vec3::splat(0.65 + 0.35 * progress);
        swing.0 -= dt;
        if swing.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn animate_damage(
    mut numbers: Query<(Entity, &mut DamageNumber, &mut Transform)>,
    time: Res<Time>,
    mut commands: Commands,
) {
    let dt = time.into_inner().delta_secs();
    for (entity, mut number, mut transform) in &mut numbers {
        transform.translation.y += 14.0 * dt;
        number.0 -= dt;
        if number.0 <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

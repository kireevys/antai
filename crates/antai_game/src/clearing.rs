use crate::map_view::MapPixels;
use crate::simulation::{PlayerInput, Session, restart_level};
use antai_core::{CombatStatus, Combatant, MAX_HEALTH, RaiderBehavior};
use bevy::{
    camera::ScalingMode,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    text::FontSize,
};

pub(super) struct ClearingPlugin;

impl Plugin for ClearingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PreUpdate,
            restart_level
                .run_if(restart_pressed)
                .after(bevy::input::InputSystems)
                .before(read_orders),
        )
        .add_plugins(crate::combat_feedback::CombatFeedbackPlugin)
        .add_systems(Startup, setup)
        .add_systems(PreUpdate, read_orders.after(bevy::input::InputSystems))
        .add_systems(
            Update,
            (
                draw_hero,
                draw_raider,
                draw_status_labels,
                update_detection_bar,
                update_status,
                update_health_bars,
            ),
        );
    }
}

#[derive(Component)]
struct HeroActor;
#[derive(Component)]
struct StatusLabel(Combatant);

#[derive(Component)]
struct RaiderActor;

#[derive(Component)]
struct MarchStatus;

#[derive(Component)]
struct HeroHealthText;

#[derive(Component)]
struct HeroHealthFill;

#[derive(Component)]
struct RaiderEquipmentText;

#[derive(Component)]
struct RaiderBarFill;

#[derive(Component)]
struct DetectionTrack;

#[derive(Component)]
struct DetectionFill;

const RAIDER_BAR_WIDTH: f32 = 28.0;

#[derive(Component, Default)]
struct CharacterMotion {
    last_position: Option<Vec2>,
}

fn pixel_art(images: &mut Assets<Image>, bytes: &[u8]) -> Result<Handle<Image>> {
    Ok(images.add(Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        default(),
    )?))
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) -> Result {
    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 480.0,
                min_height: 270.0,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
    let clearing = pixel_art(&mut images, antai_core::CLEARING_PNG)?;
    commands.spawn((
        Sprite::from_image(clearing),
        bevy::sprite::Anchor::TOP_LEFT,
        Transform::from_xyz(
            antai_core::CLEARING_TOP_LEFT.0,
            antai_core::CLEARING_TOP_LEFT.1,
            -5.,
        ),
    ));
    for rock in antai_core::OBSTACLE_SPRITES {
        let mut sprite = Sprite::from_image(pixel_art(&mut images, rock.png)?);
        sprite.custom_size = Some(Vec2::from(rock.size));
        commands.spawn((
            sprite,
            bevy::sprite::Anchor::TOP_LEFT,
            Transform::from_xyz(rock.top_left.0, rock.top_left.1, -4.0),
        ));
    }
    let voivode = pixel_art(
        &mut images,
        include_bytes!("../../../assets/sprites/voivode.png"),
    )?;
    let guard = pixel_art(
        &mut images,
        include_bytes!("../../../assets/sprites/guard.png"),
    )?;
    let mut voivode_sprite = Sprite::from_image(voivode);
    voivode_sprite.custom_size = Some(Vec2::splat(30.0));
    let mut raider_sprite = Sprite::from_image(guard);
    raider_sprite.custom_size = Some(Vec2::splat(30.0));
    raider_sprite.color = Color::srgb(0.85, 0.22, 0.18);

    commands.spawn((RaiderActor, Name::new("Raider"), raider_sprite));

    commands.spawn((
        HeroActor,
        CharacterMotion::default(),
        Name::new("Voivode"),
        voivode_sprite,
    ));
    for actor in [Combatant::Hero, Combatant::Raider] {
        let mut label = commands.spawn((
            StatusLabel(actor),
            Text2d::new(""),
            TextFont {
                font_size: FontSize::Px(7.0),
                ..default()
            },
            TextColor(Color::WHITE),
        ));
        if actor == Combatant::Raider {
            label.with_children(|parent| {
                spawn_world_bar(parent, RaiderBarFill, -6.0, Color::srgb_u8(235, 78, 64));
                spawn_world_bar(parent, DetectionFill, 6.0, Color::srgb_u8(255, 206, 67))
                    .insert((DetectionTrack, Visibility::Hidden));
            });
        }
    }
    spawn_hud(&mut commands);
    Ok(())
}

fn spawn_world_bar<'a>(
    parent: &'a mut ChildSpawnerCommands,
    fill: impl Component,
    y: f32,
    color: Color,
) -> bevy::ecs::system::EntityCommands<'a> {
    let mut track = parent.spawn((
        Sprite::from_color(
            Color::srgb_u8(42, 24, 24),
            Vec2::new(RAIDER_BAR_WIDTH + 2.0, 4.0),
        ),
        Transform::from_xyz(0.0, y, 0.1),
    ));
    track.with_children(|bar| {
        bar.spawn((
            fill,
            Sprite::from_color(color, Vec2::new(RAIDER_BAR_WIDTH, 2.0)),
            bevy::sprite::Anchor::CENTER_LEFT,
            Transform::from_xyz(-RAIDER_BAR_WIDTH / 2.0, 0.0, 0.1),
        ));
    });
    track
}

fn update_detection_bar(
    session: Res<Session>,
    mut visibility: Single<&mut Visibility, With<DetectionTrack>>,
    mut fill: Single<&mut Transform, With<DetectionFill>>,
) {
    let duel = &session.into_inner().0.duel;
    if !duel.raider.is_dead()
        && !duel.hero.is_dead()
        && let Some(progress) = duel.raider_behavior().alert_progress()
    {
        fill.scale.x = progress;
        **visibility = Visibility::Inherited;
    } else {
        **visibility = Visibility::Hidden;
    }
}

fn spawn_hud(commands: &mut Commands) {
    let ink = Color::srgba_u8(13, 17, 24, 225);
    let parchment = TextColor(Color::srgb_u8(238, 221, 177));
    commands.spawn((
        Text::new("CAMP OF THE LEGION"),
        TextFont {
            font_size: FontSize::Px(12.),
            ..default()
        },
        TextColor(Color::srgb_u8(242, 218, 164)),
        Node {
            position_type: PositionType::Absolute,
            top: px(10),
            left: percent(40),
            ..default()
        },
    ));
    commands.spawn((
        MarchStatus,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(13.),
            ..default()
        },
        parchment,
        BackgroundColor(ink),
        Node {
            position_type: PositionType::Absolute,
            top: px(30),
            left: px(12),
            padding: UiRect::axes(px(12), px(8)),
            ..default()
        },
    ));
    spawn_fighter_panel(commands, 12., "HERO  100 / 100", HeroHealthText, true, ink);
    spawn_fighter_panel(commands, 112., "RAIDER", RaiderEquipmentText, false, ink);
    commands.spawn((
        Text::new("[WASD] MOVE   [SHIFT] RUN   [LMB/SPACE] ATTACK   [P] FPS"),
        TextFont {
            font_size: FontSize::Px(12.),
            ..default()
        },
        TextColor(Color::srgb_u8(226, 211, 176)),
        BackgroundColor(ink),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(12),
            left: px(12),
            max_width: percent(75),
            padding: UiRect::axes(px(12), px(8)),
            ..default()
        },
    ));
}

fn spawn_fighter_panel<T: Component>(
    commands: &mut Commands,
    top: f32,
    label: &str,
    text: T,
    show_health_bar: bool,
    ink: Color,
) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(top),
                right: px(12),
                width: px(180),
                padding: UiRect::all(px(8)),
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                ..default()
            },
            BackgroundColor(ink),
        ))
        .with_children(|parent| {
            parent.spawn((
                text,
                Text::new(label),
                TextFont {
                    font_size: FontSize::Px(12.),
                    ..default()
                },
                TextColor(Color::srgb_u8(238, 221, 177)),
            ));

            if !show_health_bar {
                return;
            }
            parent
                .spawn((
                    Node {
                        width: percent(100),
                        height: px(9),
                        ..default()
                    },
                    BackgroundColor(Color::srgb_u8(65, 35, 35)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        HeroHealthFill,
                        Node {
                            width: percent(100),
                            height: percent(100),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u8(190, 55, 48)),
                    ));
                });
        });
}

fn restart_pressed(keys: Res<ButtonInput<KeyCode>>, session: Res<Session>) -> bool {
    let duel = &session.into_inner().0.duel;
    keys.into_inner().just_pressed(KeyCode::KeyR) && (duel.level_complete || duel.hero.is_dead())
}

fn read_orders(
    buttons: (Res<ButtonInput<KeyCode>>, Res<ButtonInput<MouseButton>>),
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    mut input: ResMut<PlayerInput>,
) {
    let input = &mut input.0;
    let (keys, mouse) = buttons;

    let axis = |positive, negative| match (positive, negative) {
        (true, false) => 1.0,
        (false, true) => -1.0,
        _ => 0.0,
    };
    input.horizontal = axis(
        keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight),
        keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft),
    );
    input.vertical = axis(
        keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp),
        keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown),
    );
    input.sprinting = keys.pressed(KeyCode::ShiftLeft) || keys.pressed(KeyCode::ShiftRight);

    let (camera, camera_transform) = camera.into_inner();
    let cursor_world = window
        .into_inner()
        .cursor_position()
        .and_then(|cursor| camera.viewport_to_world_2d(camera_transform, cursor).ok());

    if (mouse.just_pressed(MouseButton::Left) || keys.just_pressed(KeyCode::Space))
        && let Some(point) = cursor_world
    {
        input.attack_target = Some(crate::map_view::position(point));
    }
}

fn draw_hero(
    session: Res<Session>,
    input: Res<PlayerInput>,
    actor: Single<(&mut CharacterMotion, &mut Transform, &mut Sprite), With<HeroActor>>,
) {
    let (mut motion, mut transform, mut sprite) = actor.into_inner();
    let sim = &session.into_inner().0;
    let hero = &sim.duel.hero;
    let position = hero.position;
    let input = &input.into_inner().0;
    let (x, y) = position.map_pixels();
    let target_position = Vec2::new(x, y);
    let moving = motion
        .last_position
        .is_some_and(|last| last.distance_squared(target_position) > 0.0001);
    motion.last_position = Some(target_position);
    let delta = x - transform.translation.x;
    if delta != 0. {
        sprite.flip_x = delta < 0.;
    }
    // Depth tracks the feet; the sprite stands ten pixels above them.
    let depth = 1.0 - y / 256.0;

    let bob = if hero.is_dead() {
        0.0
    } else if moving {
        let cadence = if input.sprinting { 3 } else { 5 };
        match (sim.tick / cadence) % 4 {
            1 => 1.0,
            3 => 2.0,
            _ => 0.0,
        }
    } else {
        match sim.tick % 96 {
            12..=23 | 60..=71 => 1.0,
            24..=35 | 72..=83 => 0.5,
            _ => 0.0,
        }
    };
    transform.translation = Vec3::new(x, y + 10.0 + bob, depth);
}

fn draw_raider(session: Res<Session>, mut actor: Single<&mut Transform, With<RaiderActor>>) {
    let (x, y) = session.into_inner().0.duel.raider.position.map_pixels();

    let depth = 1.0 - y / 256.0;

    actor.translation = Vec3::new(x, y + 10.0, depth);
}

fn draw_status_labels(
    session: Res<Session>,
    mut labels: Query<(&StatusLabel, &mut Text2d, &mut Transform)>,
) {
    let duel = &session.into_inner().0.duel;
    for (actor, mut text, mut transform) in &mut labels {
        let fighter = match actor.0 {
            Combatant::Hero => &duel.hero,
            Combatant::Raider => &duel.raider,
        };
        let label = match fighter.status() {
            CombatStatus::Ready => "Ready",
            CombatStatus::Windup => "Windup",
            CombatStatus::Recovery => "Recovery",
            CombatStatus::Dead => "Dead",
        };
        match actor.0 {
            Combatant::Raider => {
                let caption = if fighter.is_dead() {
                    format!("{label}  0/{MAX_HEALTH} HP")
                } else {
                    let behavior = match duel.raider_behavior() {
                        RaiderBehavior::Idle => "Idle",
                        RaiderBehavior::Detecting { .. } => "Noticing",
                        RaiderBehavior::Pursuing { .. } => "Chasing",
                        RaiderBehavior::Searching { .. } => "Searching",
                    };
                    format!("{behavior} / {label}  {}/{MAX_HEALTH} HP", fighter.health())
                };
                if text.0 != caption {
                    text.0 = caption;
                }
            }
            Combatant::Hero => {
                if text.0 != label {
                    label.clone_into(&mut text.0);
                }
            }
        }
        let (x, y) = fighter.position.map_pixels();
        transform.translation = Vec3::new(x, y + 28.0, 10.0);
    }
}

fn update_status(session: Res<Session>, mut text: Single<&mut Text, With<MarchStatus>>) {
    let duel = &session.into_inner().0.duel;
    let status = if duel.hero.is_dead() {
        "Defeated  •  [R] Play again"
    } else if duel.level_complete {
        "Level complete  •  [R] Play again"
    } else {
        "PINE PASS  •  Reach the exit"
    };
    if text.0 != status {
        status.clone_into(&mut text.0);
    }
}

fn update_health_bars(
    session: Res<Session>,
    mut hero_text: Single<&mut Text, (With<HeroHealthText>, Without<RaiderEquipmentText>)>,
    mut hero_fill: Single<&mut Node, With<HeroHealthFill>>,
    mut raider_fill: Single<&mut Sprite, With<RaiderBarFill>>,
    mut raider_text: Single<&mut Text, (With<RaiderEquipmentText>, Without<HeroHealthText>)>,
) {
    let duel = &session.into_inner().0.duel;
    let hero_health = duel.hero.health();

    let hero_status = fighter_panel(&format!("HERO  {hero_health} / {MAX_HEALTH}"), &duel.hero);
    if hero_text.0 != hero_status {
        hero_text.0 = hero_status;
    }

    let raider_status = fighter_panel("RAIDER", &duel.raider);
    if raider_text.0 != raider_status {
        raider_text.0 = raider_status;
    }

    let raider_fraction = f32::from(duel.raider.health()) / f32::from(MAX_HEALTH);
    raider_fill.custom_size = Some(Vec2::new(RAIDER_BAR_WIDTH * raider_fraction, 2.0));
    hero_fill.width = percent(f32::from(hero_health) / f32::from(MAX_HEALTH) * 100.0);
}

fn fighter_panel(name: &str, fighter: &antai_core::Fighter) -> String {
    let gear = fighter.equipment;
    let weapon = gear.weapon.map_or("Empty", |weapon| weapon.name);
    let attack = gear.weapon.map_or("Unarmed", |weapon| weapon.name);
    format!(
        "{name}\nWeapon: {weapon}\nArmor: {} (+{} DEF)\n{attack}: {} ATK",
        gear.armor.name,
        gear.armor.protection,
        gear.strike().damage
    )
}

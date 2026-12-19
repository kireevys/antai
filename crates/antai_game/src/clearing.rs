use antai_core::{
    Formation, GUARD_SLOTS, HeroInput, Position, Retinue, Simulation, SquadMovement, SquadOrders,
};
use bevy::{
    camera::ScalingMode,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
    text::FontSize,
};

pub(super) struct ClearingPlugin;

impl Plugin for ClearingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup)
            .add_systems(PreUpdate, read_orders.after(bevy::input::InputSystems))
            .add_systems(Update, (draw_retinue, update_status));
    }
}

#[derive(Component)]
enum Soldier {
    Voivode,
    Guard(u8),
}

#[derive(Component)]
struct MarchStatus;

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
    let clearing = pixel_art(
        &mut images,
        include_bytes!("../../../assets/textures/pass.png"),
    )?;
    commands.spawn((
        Sprite::from_image(clearing),
        Transform::from_xyz(0., 0., -5.),
    ));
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
    let mut guard_sprite = Sprite::from_image(guard);
    guard_sprite.custom_size = Some(Vec2::new(24.0, 26.0));
    commands.spawn((
        Soldier::Voivode,
        CharacterMotion::default(),
        Name::new("Voivode"),
        voivode_sprite,
    ));
    for slot in GUARD_SLOTS {
        commands.spawn((
            Soldier::Guard(slot),
            CharacterMotion::default(),
            Name::new(format!("Guard {}", slot + 1)),
            guard_sprite.clone(),
        ));
    }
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
    commands.spawn((
        Text::new(
            "[WASD] MOVE   [SHIFT] RUN   [Q] SQUAD MOVE   [F1] FOLLOW   [F2] HOLD   [F3] LINE   [F4] CIRCLE",
        ),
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
            padding: UiRect::axes(px(12), px(8)),
            ..default()
        },
    ));
    Ok(())
}

fn read_orders(
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform)>,
    party: Res<Retinue>,
    mut input: ResMut<HeroInput>,
    mut orders: ResMut<SquadOrders>,
) {
    let keys = keys.into_inner();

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

    let (camera, camera_transform) = *camera;
    let cursor_world = window
        .cursor_position()
        .and_then(|cursor| camera.viewport_to_world_2d(camera_transform, cursor).ok());

    if keys.just_pressed(KeyCode::KeyQ) {
        if let Some(world_position) = cursor_world {
            orders.destination = Some(Position::from_world(world_position.x, world_position.y));
            orders.movement = SquadMovement::MoveTo;
        }
    }

    if keys.just_pressed(KeyCode::F1) {
        orders.movement = SquadMovement::Follow;
        orders.destination = None;
    }

    if keys.just_pressed(KeyCode::F2) {
        // Если дружина уже двигалась к точке, сохраняем эту точку.
        // Иначе закрепляем её у текущей позиции героя.
        if orders.destination.is_none() || orders.movement == SquadMovement::Follow {
            orders.destination = Some(party.leader);
        }

        orders.movement = SquadMovement::Hold;
    }
    if keys.just_pressed(KeyCode::F3) {
        orders.formation = Formation::Line;
    }
    if keys.just_pressed(KeyCode::F4) {
        orders.formation = Formation::Circle;
    }
}

fn draw_retinue(
    party: Res<Retinue>,
    sim: Res<Simulation>,
    input: Res<HeroInput>,
    mut actors: Query<(&Soldier, &mut CharacterMotion, &mut Transform, &mut Sprite)>,
) {
    let party = party.into_inner();
    let sim = sim.into_inner();
    for (actor, mut motion, mut transform, mut sprite) in &mut actors {
        let (position, phase, is_hero) = match *actor {
            Soldier::Voivode => (party.leader, 0, true),
            Soldier::Guard(i) => {
                let Some(&position) = party.guards.get(usize::from(i)) else {
                    continue;
                };
                (position, i + 1, false)
            }
        };
        let (x, y) = position.world();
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
        let depth = 1.0 - y / 256.0 + f32::from(phase) / 4096.0;
        let phase = u64::from(phase);
        let bob = if moving {
            let cadence = if is_hero && input.sprinting { 3 } else { 5 };
            match (sim.tick / cadence + phase) % 4 {
                1 => 1.0,
                3 => 2.0,
                _ => 0.0,
            }
        } else {
            match (sim.tick + phase * 11) % 96 {
                12..=23 | 60..=71 => 1.0,
                24..=35 | 72..=83 => 0.5,
                _ => 0.0,
            }
        };
        transform.translation = Vec3::new(x, y + 10.0 + bob, depth);
    }
}

fn update_status(
    party: Res<Retinue>,
    orders: Res<SquadOrders>,
    input: Res<HeroInput>,
    mut text: Single<&mut Text, With<MarchStatus>>,
) {
    let objective = if party.into_inner().assembled {
        "Retinue assembled"
    } else {
        "Rally beyond the northern pass"
    };
    let orders = orders.into_inner();
    let formation = match orders.formation {
        Formation::Line => "Line",
        Formation::Circle => "Circle",
    };
    let movement = match orders.movement {
        SquadMovement::Follow => "Follow",
        SquadMovement::Hold => "Hold",
        SquadMovement::MoveTo => "Move to",
    };
    let pace = if input.sprinting {
        "RUNNING"
    } else {
        "WALKING"
    };
    let status = format!("PINE PASS   /   {formation}   /   {movement}\n{pace}   •   {objective}");
    if text.0 != status {
        text.0 = status;
    }
}

use antai_core::{Formation, GUARD_SLOTS, Orders, Retinue, Simulation};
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
    commands.spawn((
        Soldier::Voivode,
        Name::new("Voivode"),
        Sprite::from_image(voivode),
    ));
    for slot in GUARD_SLOTS {
        commands.spawn((
            Soldier::Guard(slot),
            Name::new(format!("Guard {}", slot + 1)),
            Sprite::from_image(guard.clone()),
        ));
    }
    let ink = Color::srgba_u8(27, 39, 35, 240);
    let parchment = TextColor(Color::srgb_u8(237, 221, 179));
    commands.spawn((
        MarchStatus,
        Text::new(""),
        TextFont {
            font_size: FontSize::Px(15.),
            ..default()
        },
        parchment,
        BackgroundColor(ink),
        Node {
            position_type: PositionType::Absolute,
            top: px(12),
            left: px(12),
            padding: UiRect::axes(px(12), px(7)),
            ..default()
        },
    ));
    commands.spawn((
        Text::new("WASD  Move     1  Line     2  Column"),
        TextFont {
            font_size: FontSize::Px(15.),
            ..default()
        },
        TextColor(Color::srgb_u8(238, 226, 194)),
        BackgroundColor(ink),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(12),
            left: px(12),
            padding: UiRect::axes(px(12), px(7)),
            ..default()
        },
    ));
    Ok(())
}

fn read_orders(keys: Res<ButtonInput<KeyCode>>, mut orders: ResMut<Orders>) {
    let keys = keys.into_inner();
    let pressed = |a, b| i8::from(keys.pressed(a) || keys.pressed(b));
    orders.horizontal =
        pressed(KeyCode::KeyD, KeyCode::ArrowRight) - pressed(KeyCode::KeyA, KeyCode::ArrowLeft);
    orders.vertical =
        pressed(KeyCode::KeyW, KeyCode::ArrowUp) - pressed(KeyCode::KeyS, KeyCode::ArrowDown);
    if keys.just_pressed(KeyCode::Digit1) {
        orders.formation = Formation::Line;
    }
    if keys.just_pressed(KeyCode::Digit2) {
        orders.formation = Formation::Column;
    }
}

fn draw_retinue(
    party: Res<Retinue>,
    sim: Res<Simulation>,
    mut actors: Query<(&Soldier, &mut Transform, &mut Sprite)>,
) {
    let party = party.into_inner();
    let sim = sim.into_inner();
    for (actor, mut transform, mut sprite) in &mut actors {
        let (position, phase) = match *actor {
            Soldier::Voivode => (party.leader, 0),
            Soldier::Guard(i) => {
                let Some(&position) = party.guards.get(usize::from(i)) else {
                    continue;
                };
                (position, i + 1)
            }
        };
        let (x, y) = position.world();
        let delta = x - transform.translation.x;
        if delta != 0. {
            sprite.flip_x = delta < 0.;
        }
        // Depth tracks the feet; the sprite stands ten pixels above them.
        let depth = 1.0 - y / 256.0 + f32::from(phase) / 4096.0;
        let moving = delta != 0. || (depth - transform.translation.z).abs() > 0.0001;
        let step = if moving && (sim.tick / 6 + u64::from(phase)) % 2 == 1 {
            1.0
        } else {
            0.0
        };
        transform.translation = Vec3::new(x, y + 10.0 + step, depth);
    }
}

fn update_status(
    party: Res<Retinue>,
    orders: Res<Orders>,
    mut text: Single<&mut Text, With<MarchStatus>>,
) {
    let objective = if party.into_inner().assembled {
        "Retinue assembled"
    } else {
        "Rally beyond the northern pass"
    };
    let formation = match orders.into_inner().formation {
        Formation::Line => "Line",
        Formation::Column => "Column",
    };
    let status = format!("PINE PASS   /   {formation}\n{objective}");
    if text.0 != status {
        text.0 = status;
    }
}

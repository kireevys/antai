mod clearing;
mod combat_feedback;
mod event_log;
mod fps;
mod map_view;
mod simulation;
use bevy::prelude::*;
use simulation::SimulationPlugin;

#[cfg(all(
    feature = "dev",
    debug_assertions,
    not(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))
))]
mod dev;

fn main() {
    let mut app = App::new();
    app.add_plugins(
        DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title: "ANTAI".into(),
                    resolution: (1280, 720).into(),
                    resizable: true,
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            })
            .set(ImagePlugin::default_nearest()),
    )
    .insert_resource(ClearColor(Color::srgb_u8(38, 57, 51)))
    .add_plugins(SimulationPlugin)
    .add_plugins((
        clearing::ClearingPlugin,
        fps::FpsPlugin,
        event_log::EventLogPlugin,
    ));

    #[cfg(all(
        feature = "dev",
        debug_assertions,
        not(any(target_arch = "wasm32", target_os = "android", target_os = "ios"))
    ))]
    app.add_plugins(dev::DevelopmentPlugin);

    app.run();
}

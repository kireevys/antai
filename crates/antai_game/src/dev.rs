use bevy::{diagnostic::EntityCountDiagnosticsPlugin, prelude::*};
use bevy_brp_extras::BrpExtrasPlugin;

pub(super) struct DevelopmentPlugin;

impl Plugin for DevelopmentPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            EntityCountDiagnosticsPlugin::default(),
            BrpExtrasPlugin::default(),
        ));
    }
}

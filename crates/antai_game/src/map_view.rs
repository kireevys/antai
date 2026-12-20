use antai_core::{Position, units::MAP_PIXELS_PER_METRE};
use bevy::math::Vec2;

pub(super) fn pixels(metres: f32) -> f32 {
    metres * f32::from(MAP_PIXELS_PER_METRE)
}

pub(super) fn position(point: Vec2) -> Position {
    let metres = point / f32::from(MAP_PIXELS_PER_METRE);
    Position::from_metres(metres.x, metres.y)
}

pub(super) trait MapPixels {
    fn map_pixels(self) -> (f32, f32);
}

impl MapPixels for Position {
    fn map_pixels(self) -> (f32, f32) {
        let (x, y) = self.metres();
        (pixels(x), pixels(y))
    }
}

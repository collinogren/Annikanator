use bevy::camera::Camera2d;
use bevy::prelude::Commands;

pub(crate) fn init(mut commands: Commands) {
    commands.spawn(Camera2d);
}

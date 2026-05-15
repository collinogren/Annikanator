use bevy::color::Color;
use bevy::math::{Vec3, Vec4};
use bevy::mesh::{Mesh, Mesh2d};
use bevy::prelude::{Asset, Assets, Commands, MeshMaterial2d, Rectangle, Res, ResMut, Transform, TypePath};
use bevy::render::render_resource::{AsBindGroup};
use bevy::shader::ShaderRef;
use bevy::sprite_render::Material2d;
use bevy::time::Time;
use rand::Rng;

const SHADER_ASSET_PATH: &str = "shaders/annikanator_simple.wgsl";

fn random_color() -> Color {
    let mut rng = rand::rng();

    let higher = rand::random_range(0..=2);

    let r = rng.random_range(if higher == 0 {0.8} else { 0.0 }..=if higher == 0 { 1.0 } else { 0.75 });
    let g = rng.random_range(if higher == 1 {0.8} else { 0.0 }..=if higher == 1 { 1.0 } else { 0.75 });
    let b = rng.random_range(if higher == 2 {0.8} else { 0.0 }..=if higher == 2 { 1.0 } else { 0.75 });

    Color::linear_rgb(r, g, b)
}
pub(crate) fn init(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<AnnikanatorSimpleMaterial>>,
    time: Res<Time>,
) {
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::default())),
        MeshMaterial2d(materials.add(AnnikanatorSimpleMaterial {
            seed: Vec4::splat(time.elapsed_secs())
        })),
        Transform::default().with_scale(Vec3::splat(10000.0))
    ));
}

pub(crate) fn annikanate(
    time: Res<Time>,
    mut materials: ResMut<Assets<AnnikanatorSimpleMaterial>>,
) {
    for material in materials.iter_mut() {
        material.1.seed = Vec4::splat(time.elapsed_secs());
    }
}

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct AnnikanatorSimpleMaterial {
    #[uniform(0)]
    seed: Vec4,
}

impl Material2d for AnnikanatorSimpleMaterial {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}
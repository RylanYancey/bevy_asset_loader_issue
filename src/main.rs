use bevy::{
    camera::{Exposure, PhysicalCameraParameters},
    core_pipeline::Skybox,
    prelude::*,
};

use bevy_asset_loader::asset_collection::{AssetCollection, AssetCollectionApp};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_collection::<SkyboxAssets>()
        .add_systems(Startup, spawn_camera)
        .run();
}

#[derive(AssetCollection, Resource)]
struct SkyboxAssets {
    #[asset(path = "cubemap.png", image(array_texture_layers = 6))]
    cubemap: Handle<Image>,
}

fn spawn_camera(mut commands: Commands, skybox: Res<SkyboxAssets>) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 1.0, 0.0).looking_to(Vec3::X, Vec3::Y),
        Exposure::from_physical_camera(PhysicalCameraParameters {
            aperture_f_stops: 1.0,
            shutter_speed_s: 1.0 / 125.0,
            sensitivity_iso: 100.0,
            sensor_height: 0.01866,
        }),
        Skybox {
            image: skybox.cubemap.clone(),
            ..default()
        },
    ));
}

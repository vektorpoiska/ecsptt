
// external
use bevy::prelude::*;

// local
use crate::state::AppEntity;


// TODO: Use PanCamera with native control implementation, https://docs.rs/bevy/0.18.1/bevy/camera_controller/pan_camera/index.html

#[derive(Component, Reflect)]
#[component(immutable)]
#[require(Camera2d)]
#[require(Camera)]
#[require(Transform)]
pub struct Main2DCamera;



pub struct CameraLocalPlugin;

impl Plugin for CameraLocalPlugin {
    
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera);
    }
}

fn setup_camera(mut commands: Commands) {

    let projection = OrthographicProjection{
        // near: 0.0,
        // far: 1000.0,
        ..OrthographicProjection::default_2d()
    };

    let camera_pos = Transform::IDENTITY
        .with_translation(vec3(0.0, 0.0, 0.0));

    commands.spawn((
        AppEntity,
        Name::new("Main2DCamera"),
        Main2DCamera,
        Camera2d::default(), Projection::Orthographic(projection),
        Camera{ clear_color: ClearColorConfig::Default, ..default() },
        camera_pos,
    ));
}

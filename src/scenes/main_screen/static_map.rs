
// external
use bevy::prelude::*;
use bevy::color::Color;

// local
use super::SELF_SCENE_STATE;
use crate::state::AppEntity;



pub const STATIC_MAP_SIZE: (u32, u32) = (
    crate::window_config::WINDOW_SIZE.0 * 3,
    crate::window_config::WINDOW_SIZE.1 * 3
);

const BACKGROUND_RECTANGLE_SIZE: Vec2 = Vec2::new(STATIC_MAP_SIZE.0 as f32, STATIC_MAP_SIZE.1 as f32);
const BACKGROUND_RECTANGLE_BORDER_PIXELS: Vec2 = Vec2::new(64.0, 64.0);


#[derive(Component, Reflect)]
struct StaticMapBackGround;

pub(super) struct StaticMap;

impl Plugin for StaticMap {
    
    fn build(&self, app: &mut App) {

        app.add_systems(OnEnter(SELF_SCENE_STATE), setup_static_map);
        app.add_systems(Update, keep_main_2d_camera_near_static_map.run_if(in_state(SELF_SCENE_STATE)));
    }
}


fn setup_static_map(mut commands: Commands) {
    
    commands.queue_spawn_scene(bsn!{

        AppEntity
        #StaticMapBackGround
        
        Mesh2d(asset_value(Rectangle::from_size(BACKGROUND_RECTANGLE_SIZE)))
        MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.0, 1.0, 0.0)))
        Transform::default()
        
        Children [

            AppEntity
            #StaticMapBorderRectangle

            Mesh2d(asset_value(Rectangle::from_size(BACKGROUND_RECTANGLE_SIZE + BACKGROUND_RECTANGLE_BORDER_PIXELS)))
            MeshMaterial2d<ColorMaterial>(asset_value(Color::srgb(0.0, 0.0, 0.0)))
            Transform { translation: { vec3(0.0, 0.0, -1.0) } }
        ]
    });
}


fn keep_main_2d_camera_near_static_map(
    transform_query: Single<&mut Transform, (With<crate::camera::Main2DCamera>, Changed<Transform>)>
) {

    const BHX: f32 = BACKGROUND_RECTANGLE_SIZE.x / 2.0;
    const BHY: f32 = BACKGROUND_RECTANGLE_SIZE.y / 2.0;

    let mut transform = transform_query.into_inner();
    let t = transform.translation;
    
    let nx = t.x.min(BHX).max(-BHX);
    let ny = t.y.min(BHY).max(-BHY);
    transform.translation = Vec2::new(nx, ny).extend(t.z);
}

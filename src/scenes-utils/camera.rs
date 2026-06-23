
// external
use bevy::prelude::*;
use bevy::camera_controller::pan_camera::{PanCameraPlugin, PanCamera, MousePanSettings};

// local
use crate::state::AppEntity;



#[derive(Component, Reflect)]
#[component(immutable)]
#[require(Camera2d)]
#[require(Camera)]
#[require(Transform)]
pub struct Main2DCamera;


pub struct CameraLocalPlugin;

impl Plugin for CameraLocalPlugin {
    
    fn build(&self, app: &mut App) {

        if app.is_plugin_added::<PanCameraPlugin>() == false {
            app.add_plugins(PanCameraPlugin);
        }

        app.add_systems(Startup, setup_camera);

        // INFO: After the MousePanSettings fix is released, that should be removed
        app.add_observer(patch_mouse_pan::add_window_observer);
        app.add_observer(patch_mouse_pan::remove_window_observer);
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn((

        AppEntity,
        Name::new("Main2DCamera"),
        Main2DCamera,

        Camera2d::default(),
        Projection::Orthographic(OrthographicProjection::default_2d()),
        Camera{ clear_color: ClearColorConfig::Default, ..default() },
        build_pan_camera_controller(),
    ));
}

const MIN_ZOOM: f32 = 0.1;
const MAX_ZOOM: f32 = 5.0;
const ZOOM_SPEED: f32 = 0.1;
const PAN_SPEED: f32 = 500.0;
const MOUSE_PAN_ENABLED: bool = true;
const MOUSE_PAN_BUTTON: PointerButton = PointerButton::Secondary;

fn build_pan_camera_controller() -> PanCamera {

    return PanCamera {
        min_zoom: MIN_ZOOM, max_zoom: MAX_ZOOM, zoom_speed: ZOOM_SPEED,
        key_zoom_in: Some(KeyCode::Equal), key_zoom_out: Some(KeyCode::Minus),
        pan_speed: PAN_SPEED,
        mouse_pan_settings: MousePanSettings { enabled: false /* INFO: only until the current impl is fixed */, button: MouseButton::Right },
        ..default()
    };
}


// =============================================================================
// Custom Mouse Pan implementation
// ============================================================================= 
/*  NOTE: 
        This is a copy from the latest patch to the pan camera implementation.
        After a new version with the patch is released, that code can be removed.
        Commit: 'https://github.com/bevyengine/bevy/commit/f01eff8b55813e348ee30fc54f7382fc33b4de90' */

mod patch_mouse_pan {

    use super::{MOUSE_PAN_ENABLED, MOUSE_PAN_BUTTON};
    
    use bevy::prelude::*;
    use bevy::camera_controller::pan_camera::PanCamera;
    use bevy::camera::RenderTarget;
    use bevy::window::{PrimaryWindow, WindowRef};
    
    /// A component attached to window entities that holds the id of an
    /// active `handle_mouse_pan` observer. It is None if there is no
    /// such observer.
    #[derive(Component)]
    pub(super) struct HandleMousePanObserver(Option<Entity>);
    
    pub(super) fn add_window_observer(
        drag_start: On<Pointer<DragStart>>,
        mut commands: Commands,
        render_targets: Query<&RenderTarget, With<PanCamera>>,
        primary_window: Single<Entity, With<PrimaryWindow>>,
    ) {
        for render_target in render_targets.iter() {
            if let RenderTarget::Window(window) = render_target {
                let entity = match window {
                    WindowRef::Primary => primary_window.entity(),
                    WindowRef::Entity(entity) => *entity,
                };
                if entity == drag_start.entity {
                    let observer_id = commands
                        .spawn(Observer::new(handle_mouse_pan).with_entity(entity))
                        .id();
                    commands
                        .entity(entity)
                        .insert(HandleMousePanObserver(Some(observer_id)));
                }
            }
        }
    }
    
    pub(super) fn remove_window_observer(
        drag_end: On<Pointer<DragEnd>>,
        mut commands: Commands,
        render_targets: Query<&RenderTarget, With<PanCamera>>,
        mut handle_mouse_pan_observer: Query<&mut HandleMousePanObserver>,
        primary_window: Single<Entity, With<PrimaryWindow>>,
    ) {
        for render_target in render_targets.iter() {
            if let RenderTarget::Window(window) = render_target {
                let entity = match window {
                    WindowRef::Primary => primary_window.entity(),
                    WindowRef::Entity(entity) => *entity,
                };
                if entity == drag_end.entity
                    && let Ok(mut observer) = handle_mouse_pan_observer.get_mut(entity)
                    && let Some(observer_entity) = observer.0.take()
                {
                    commands.entity(observer_entity).despawn();
                }
            }
        }
    }
    
    fn handle_mouse_pan(
        drag: On<Pointer<Drag>>,
        mut pan_cameras: Query<(&Camera, &GlobalTransform, &mut Transform, &PanCamera)>,
    ) {
        for (camera, global_transform, mut transform, pan_camera_controller) in pan_cameras.iter_mut() {
            if !pan_camera_controller.enabled
                || !MOUSE_PAN_ENABLED
                || drag.button != MOUSE_PAN_BUTTON
            {
                return;
            }
    
            let Ok(camera_screen_position) =
                camera.world_to_viewport(global_transform, transform.translation)
            else {
                continue;
            };
    
            let offset_camera_screen_position = camera_screen_position + drag.delta * -1.; // inverted feels more natural
    
            let Ok(new_camera_position) =
                camera.viewport_to_world_2d(global_transform, offset_camera_screen_position)
            else {
                continue;
            };
    
            transform.translation = new_camera_position.extend(transform.translation.z);
        }
    }
}

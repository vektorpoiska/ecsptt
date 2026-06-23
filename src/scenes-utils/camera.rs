
// external
use bevy::prelude::*;
use bevy::camera_controller::pan_camera::{PanCameraPlugin, PanCamera, MousePanSettings};
use bevy::ecs::system::{LocalBuilder, ParamBuilder};

// local
use crate::state::AppEntity;
use crate::default_font::AppDefaultFont;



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

        let widget_update_scheduler = (
            ParamBuilder::resource(),
            LocalBuilder::<Timer>(Timer::from_seconds(1.0 / 24.0, TimerMode::Repeating))
        ).build_system(main_2d_camera_widget_update_scheduler);

        app.add_systems(Startup, (setup_camera, setup_camera_info_widget));
        app.add_systems(Update, update_main_2d_camera_info_widget.run_if(widget_update_scheduler));

        // INFO: After the MousePanSettings fix is released, that should be removed
        app.add_observer(patch_mouse_pan::add_window_observer);
        app.add_observer(patch_mouse_pan::remove_window_observer);
    }
}

fn setup_camera(mut commands: Commands) {

    const CLEAR_COLOR_WHITE_LEVEL: f32 = 0.7;
    let clear_color = Color::from(
        Srgba::gray(CLEAR_COLOR_WHITE_LEVEL)
    );

    commands.spawn((
        
        // Markers
        AppEntity,
        Name::new("Main2DCamera"),
        Main2DCamera,
        IsDefaultUiCamera,

        // Body
        Camera2d::default(),
        Projection::Orthographic(OrthographicProjection::default_2d()),
        Camera{ clear_color: ClearColorConfig::Custom(clear_color), ..default() },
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
// Camera status widget
// ============================================================================= 

// TODO: função para fazer o setup do widget
// TODO: marker para poder fazer queries para atualizar o display
// TODO: função para atualização do display

#[derive(Component, Reflect)]
#[component(immutable)]
struct Main2DCameraInfoWidgetTextNode;

#[derive(Component, Reflect)]
struct Main2DCameraInfoWidgetTextCurrentValue(Vec2, f32);


fn setup_camera_info_widget(mut commands: Commands, d_font: Res<AppDefaultFont>) {
    
    use bevy::color::palettes::basic::{BLACK};
    
    
    let container = (

        AppEntity,
        Name::from("Main2DCamera info widget root container"),
        
        Node {
            width: percent(100.0),
            height: percent(100.0),
            justify_content: JustifyContent::Start,
            ..default()
        },
        Visibility::default(),
    );

    let widget_window = (

        AppEntity,
        Name::from("Main2DCamera info widget window"),
        
        Node {
            max_height: Val::Px(25.0),
            max_width: Val::Percent(100.0),
            flex_direction: FlexDirection::Row,
            border: UiRect::all(Val::Px(2.0)),
            margin: UiRect::px(10.0, 0.0, 10.0, 0.0),
            ..default()
        },
        BackgroundColor(Color::from(Srgba::BLACK.with_alpha(0.5))),
        BorderColor::from(BLACK),
        // TODO: border radius
    );

    let widget_vertical_centralizer = (

        AppEntity,
        Name::from("Main2DCamera info widget vertical centralizer"),
        
        Node {
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            ..default()
        },
    );

    let widget_text = (

        AppEntity,
        Name::from("Main2DCamera info widget text node"),
        Main2DCameraInfoWidgetTextNode,
        
        Node {
            ..default()
        },
        Main2DCameraInfoWidgetTextCurrentValue(Vec2::ZERO, 0.0),
        Text::from("<uninitialized>"),
        TextFont{ font: FontSource::Handle(d_font.font_handle.clone()), font_size: FontSize::Px(15.0), ..default()},
        TextLayout::justify(Justify::Center),
    );

    let txt = commands.spawn(widget_text).id();
    let wd_vc = commands.spawn(widget_vertical_centralizer).add_child(txt).id();
    let wd = commands.spawn(widget_window).add_child(wd_vc).id();
    commands.spawn(container).add_child(wd);
}


fn update_main_2d_camera_info_widget(
    transform_query: Single<&Transform, (With<Main2DCamera>, Changed<Transform>)>,
    text_state_query: Single<(&mut Text, &mut Main2DCameraInfoWidgetTextCurrentValue), With<Main2DCameraInfoWidgetTextNode>>,
) {
    
    let transform = transform_query.into_inner();
    let t = transform.translation.xy();
    let scale = transform.scale.x;

    let (mut text, mut current_state) = text_state_query.into_inner();

    // only rebuild the ui content if necessary
    if (t == current_state.0) && (scale == current_state.1) {
        return;
    }

    // rebuild the widget content
    text.clear();
    text.push_str(&format!("X: {:^12.3} Y: {:^12.3} Scale: {:^6.2}",
        t.x, t.y, scale
    ));

    // update the current state
    current_state.0 = t;
    current_state.1 = scale;
}

fn main_2d_camera_widget_update_scheduler(time: Res<Time>, mut timer: Local<Timer>) -> bool {
    timer.tick(time.delta());
    return timer.just_finished();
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


// builtin
use std::time::Duration;

// external
use bevy::{prelude::*, window::WindowResolution};



// =============================================================================
// Window setup
// ============================================================================= 

pub const WINDOW_SIZE: (u32, u32) = (640, 640);
pub const WINDOW_MAX_FPS: u64 = 30;
pub const USE_VSYNC: bool = true;


pub fn gen_window_init_configs() -> Window {

    let present_mode = if USE_VSYNC {
        bevy::window::PresentMode::Fifo
    }
    else {
        bevy::window::PresentMode::Immediate
    };

    return Window {
        title: "Ecsptt".into(),
        resolution: WindowResolution::new(WINDOW_SIZE.0, WINDOW_SIZE.1),
        present_mode: present_mode,
        ..default()
    }
}

pub fn inspect_window(window: Single<&Window, With<bevy::window::PrimaryWindow>>) {

    info!("Window logical size: {}x{}", window.width(), window.height());
    info!("Window physical size: {}x{}", window.physical_width(), window.physical_height());
    info!("Scale factor: {}", window.scale_factor());
}

pub fn setup_window_refresh_rate(mut winit_settings: ResMut<bevy::winit::WinitSettings>) {
    
    winit_settings.focused_mode = bevy::winit::UpdateMode::reactive(
        Duration::from_secs_f64(1.0 / (WINDOW_MAX_FPS as f64))
    );
    winit_settings.unfocused_mode = bevy::winit::UpdateMode::reactive_low_power(
        Duration::from_secs_f64(1.0 / 24.0)
    );

    info!("Window update settings: VSync: {}, Max FPS: {}", if USE_VSYNC { "Yes" } else { "No" }, WINDOW_MAX_FPS);
}

pub fn handle_window_close_input(
    mut commands: Commands,
    window: Single<(Entity, &Window), With<bevy::window::PrimaryWindow>>,
    input: Res<ButtonInput<KeyCode>>,
) {

    let (window_entity, window) = window.into_inner();
    
    if !window.focused {
        return;
    }

    if input.just_pressed(KeyCode::Escape) {
        commands.entity(window_entity).despawn();
    }
}





// =============================================================================
// Camera
// ============================================================================= 

// TODO: Use PanCamera with native control implementation, https://docs.rs/bevy/0.18.1/bevy/camera_controller/pan_camera/index.html

#[derive(Component)]
#[component(immutable)]
#[require(Camera2d)]
#[require(Camera)]
#[require(Transform)]
struct __EntityCamera2D;

pub fn setup_camera(mut commands: Commands) {

    let projection = OrthographicProjection{
        // near: 0.0,
        // far: 1000.0,
        ..OrthographicProjection::default_2d()
    };

    let camera_pos = Transform::IDENTITY
        .with_translation(vec3(0.0, 0.0, 0.0));

    commands.spawn((
        __EntityCamera2D,
        Camera2d::default(), Projection::Orthographic(projection),
        Camera{ clear_color: ClearColorConfig::Default, ..default() },
        camera_pos,
    ));
}

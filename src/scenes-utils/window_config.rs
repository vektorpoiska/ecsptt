
// builtin
use std::time::Duration;

// external
use bevy::prelude::*;
use bevy::{window::PresentMode, window::WindowResolution};



pub const WINDOW_SIZE: (u32, u32) = (720, 720);
pub const WINDOW_MAX_FPS: u64 = 60;
pub const USE_VSYNC: bool = true;



pub struct WindowConfigLocalPlugin;

impl WindowConfigLocalPlugin {

    pub fn gen_window_plugin_config() -> WindowPlugin {
        
        let window = Window {
            title: "Ecsptt".into(),
            resolution: WindowResolution::new(WINDOW_SIZE.0, WINDOW_SIZE.1).with_scale_factor_override(1.0),
            present_mode: if USE_VSYNC { PresentMode::Fifo } else { PresentMode::Immediate },
            ..default()
        };
    
        return WindowPlugin { primary_window: Some(window), close_when_requested: true, ..default() };
    }
}

impl Plugin for WindowConfigLocalPlugin {

    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (window_post_setup, setup_window_refresh_rate));
        app.add_systems(Last, handle_window_close_input);
    }
}



fn window_post_setup(mut window: Single<&mut Window, With<bevy::window::PrimaryWindow>>) {

    let log_window_data = |window: &Window| {
        info!("Window physical size:\t{}x{}", window.physical_width(), window.physical_height());
        info!("Window logical size:\t{}x{}", window.width(), window.height());
        info!("Base scale factor: {}", window.resolution.base_scale_factor());
        info!("Scale factor: {}", window.scale_factor());
    };
    
    info!("Requested window physical size: {}x{}", WINDOW_SIZE.0, WINDOW_SIZE.1);
    log_window_data(&window);
    
    let base_scale_factor = window.resolution.base_scale_factor();
    if base_scale_factor != window.resolution.scale_factor() {
        warn!("Overriding the scale factor to the base one, in order to support displays with fractional scaling");
        window.resolution.set_scale_factor_override(Some(base_scale_factor));
        log_window_data(&window);
    }
}

fn setup_window_refresh_rate(mut winit_settings: ResMut<bevy::winit::WinitSettings>) {
    
    winit_settings.focused_mode = bevy::winit::UpdateMode::reactive(
        Duration::from_secs_f64(1.0 / (WINDOW_MAX_FPS as f64))
    );
    winit_settings.unfocused_mode = bevy::winit::UpdateMode::reactive_low_power(
        Duration::from_secs_f64(1.0 / 24.0)
    );

    info!("Window update settings: VSync: {}, Max FPS: {}", if USE_VSYNC { "Yes" } else { "No" }, WINDOW_MAX_FPS);
}

fn handle_window_close_input(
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

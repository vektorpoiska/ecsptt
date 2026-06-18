
// builtin
use std::time::Duration;

// external
use bevy::prelude::*;
use bevy::{window::PresentMode, window::WindowResolution};



pub const WINDOW_SIZE: (u32, u32) = (640, 640);
pub const WINDOW_MAX_FPS: u64 = 30;
pub const USE_VSYNC: bool = true;



pub struct WindowConfigLocalPlugin;

impl WindowConfigLocalPlugin {

    pub fn gen_window_plugin_config() -> WindowPlugin {
        
        let window = Window {
            title: "Ecsptt".into(),
            resolution: WindowResolution::new(WINDOW_SIZE.0, WINDOW_SIZE.1),
            present_mode: if USE_VSYNC { PresentMode::Fifo } else { PresentMode::Immediate },
            ..default()
        };
    
        return WindowPlugin { primary_window: Some(window), close_when_requested: true, ..default() };
    }
}

impl Plugin for WindowConfigLocalPlugin {

    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (inspect_window, setup_window_refresh_rate));
        app.add_systems(Last, handle_window_close_input);
    }
}



fn inspect_window(window: Single<&Window, With<bevy::window::PrimaryWindow>>) {

    info!("Window logical size: {}x{}", window.width(), window.height());
    info!("Window physical size: {}x{}", window.physical_width(), window.physical_height());
    info!("Scale factor: {}", window.scale_factor());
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

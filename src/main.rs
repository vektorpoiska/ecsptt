
// modules
mod camera;
mod core_systems;
mod default_font;
mod window_config;


// builtin
use std::time::Duration;

// external
use bevy::prelude::*;
use bevy::diagnostic::{LogDiagnosticsPlugin, FrameTimeDiagnosticsPlugin};

// local
use core_systems::{
    setup_entities,
    handle_input,
};
use window_config::WindowConfigLocalPlugin;
use camera::CameraLocalPlugin;
use default_font::DefaultFontLocalPlugin;



const DIAGNOSTICS_LOGGING_INTERVAL_SECS: u64 = 2;

fn main() {

    setup_logging_system();
    let mut app = App::new();

    
    // ---------------------------------------------------------------------
    // Plugins

    app.add_plugins(DefaultPlugins.build()
        .disable::<bevy::log::LogPlugin>()
        .set::<AssetPlugin>(AssetPlugin { watch_for_changes_override: Some(false), ..default() })
        .set::<WindowPlugin>(WindowConfigLocalPlugin::gen_window_plugin_config())
        .add(LogDiagnosticsPlugin{ wait_duration: Duration::from_secs(DIAGNOSTICS_LOGGING_INTERVAL_SECS), ..default() })
        .add(FrameTimeDiagnosticsPlugin::default())
    );

    
    // ---------------------------------------------------------------------
    // Local Plugins

    app.add_plugins(WindowConfigLocalPlugin);
    app.add_plugins(DefaultFontLocalPlugin);
    app.add_plugins(CameraLocalPlugin);

    
    // ---------------------------------------------------------------------
    // Systems

    app.add_systems(Startup, setup_entities);
    app.add_systems(Update, handle_input);
    

    // ---------------------------------------------------------------------
    // Startup

    app.run();
}



// =============================================================================
// Logging
// ============================================================================= 

fn setup_logging_system() {
    
    let max_level = if cfg!(feature = "bevy_debug_features") {
        tracing_subscriber::filter::LevelFilter::DEBUG
    } else {
        tracing_subscriber::filter::LevelFilter::INFO
    }.to_string().to_lowercase();

    let global_level = if cfg!(feature = "enable_bevy_logging") {
        tracing_subscriber::filter::LevelFilter::DEBUG
    } else {
        tracing_subscriber::filter::LevelFilter::INFO
    }.to_string().to_lowercase();

    let filter = format!("{global_level},wgpu_hal=warn,ecsptt={max_level}");
    
    tracing_subscriber::fmt()
        .with_env_filter(&filter)
        .with_ansi(true)
        .with_thread_ids(false)
        .with_thread_names(false)
        .with_line_number(false)
        .with_file(false)
        .with_timer(tracing_subscriber::fmt::time::ChronoLocal::new("%H:%M:%S".to_owned()))
        .compact()
        .fmt_fields(tracing_subscriber::fmt::format::PrettyFields::default())
        .init();

    info!("Logging system initialized!");
}

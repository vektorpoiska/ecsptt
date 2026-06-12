
mod graphics;
mod core_systems;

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
use graphics::{
    gen_window_init_configs,
    inspect_window,
    handle_window_close_input,
    setup_window_refresh_rate,
    setup_camera,
};


const DIAGNOSTICS_LOGGING_INTERVAL_SECS: u64 = 2;

fn main() {

    setup_logging_system();
    let mut app = App::new();

    /* ------------------------------- plugins ------------------------------ */

    app.add_plugins(DefaultPlugins.build()
        .disable::<bevy::log::LogPlugin>()
        .set::<AssetPlugin>(AssetPlugin { watch_for_changes_override: Some(false), ..default() })
        .set::<WindowPlugin>(WindowPlugin { primary_window: Some(gen_window_init_configs()), close_when_requested: true, ..default() })
        .add(LogDiagnosticsPlugin{ wait_duration: Duration::from_secs(DIAGNOSTICS_LOGGING_INTERVAL_SECS), ..default() })
        .add(FrameTimeDiagnosticsPlugin::default())
    );

    /* -------------------------- resources/assets -------------------------- */

    app.init_asset::<Font>();

    /* ------------------------------- systems ------------------------------ */

    app.add_systems(PreStartup, setup_default_font);
    app.add_systems(Startup, (inspect_window, setup_window_refresh_rate, setup_camera, setup_entities));
    app.add_systems(Update, handle_input);
    app.add_systems(Last, handle_window_close_input);
    
    /* ------------------------------- startup ------------------------------ */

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



// =============================================================================
// Font/Text management
// ============================================================================= 

const DEFAULT_FONT_PATH: &'static str = "fonts/FiraSans-Regular.ttf";

#[derive(Resource)]
pub struct DefaultFont {
    font_handle: Handle<Font>,
}

fn setup_default_font(mut cmd: Commands, asset_server: Res<AssetServer>) {

    let font_handle: Handle<Font> = asset_server.load(DEFAULT_FONT_PATH);
    assert!(font_handle.is_strong());
    cmd.insert_resource(DefaultFont{font_handle});
}

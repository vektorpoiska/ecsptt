
// =============================================================================
// Modules
// ============================================================================= 

// ---------------------------------------------------------------------
// App Infrastructure 

#[path = "state.rs"]                           pub mod state;
#[path = "scenes-utils/top_level_entities.rs"] pub mod top_level_entities;
#[path = "scenes-utils/app_state_dump.rs"]     pub mod app_state_dump;
#[path = "scenes-utils/default_font.rs"]       pub mod default_font;
#[path = "scenes-utils/camera.rs"]             pub mod camera;
#[path = "scenes-utils/window_config.rs"]      pub mod window_config;

// ---------------------------------------------------------------------
// Scenes

#[path = "scenes/main_screen.rs"]              mod main_screen;
#[path = "scenes/menu_screen.rs"]              mod menu_screen;
#[path = "scenes/exit_screen.rs"]              mod exit_screen;



// builtin
use std::time::Duration;

// external
use bevy::prelude::*;
use bevy::diagnostic::{LogDiagnosticsPlugin, FrameTimeDiagnosticsPlugin, DiagnosticPath};

// local
use window_config::WindowConfigLocalPlugin;
use camera::CameraLocalPlugin;
use default_font::DefaultFontLocalPlugin;
use top_level_entities::TopLevelEntitiesLocalPlugin;
use app_state_dump::AppStateDumpPlugin;


// TODO: pan camera implementation
//       TODO: display the camera position and scale at the screen as text(use gui instead of 2d text?)
//       TODO: to delay the detection of a chunk visibility, implement hard limits for the camera position, and maybe scale too

// TODO: implementar sistema de gerenciamento de cenas mudanças de estado
//       TODO: Expandir e adaptar o sistema de entidades-bloco atual, adicionando nesse "estado principal" do app um sistema de pause, com um popup visível e o congelamento das cenas durante esse estado
//       TODO: Implementar sistema de stack de estados, com uma stack global dos estados atuais, diretamente ligado a um sistema para enviar eventos para as entidades topo sobre a mudança de estado(ou talvez só a que representava o topo anterior do estado)



fn main() {

    setup_logging_system();
    let mut app = App::new();

    // ---------------------------------------------------------------------
    // App type registry

    app.insert_resource(AppTypeRegistry::new_with_derived_types());
    
    // ---------------------------------------------------------------------
    // Setup default plugins

    app.add_plugins(DefaultPlugins.build()
        .disable::<bevy::log::LogPlugin>()
        .set::<AssetPlugin>(AssetPlugin { watch_for_changes_override: Some(false), ..default() })
        .set::<WindowPlugin>(WindowConfigLocalPlugin::gen_window_plugin_config())
    );

    // setup diagnostics plugins
    setup_app_diagnostics(&mut app);

    // ---------------------------------------------------------------------
    // Local Plugins

    app.add_plugins(WindowConfigLocalPlugin);
    app.add_plugins(TopLevelEntitiesLocalPlugin);
    app.add_plugins(AppStateDumpPlugin);
    app.add_plugins(DefaultFontLocalPlugin);
    app.add_plugins(CameraLocalPlugin);

    // ---------------------------------------------------------------------
    // State setup

    app.init_state::<crate::state::AppState>();

    // ---------------------------------------------------------------------
    // State plugins

    app.add_plugins(menu_screen::MenuScreenPlugin);
    app.add_plugins(main_screen::MainScreenPlugin);
    app.add_plugins(exit_screen::ExitScreenPlugin);
    app.add_systems(OnEnter(state::AppState::AppStartup), |mut game_state: ResMut<NextState<state::AppState>>| {
        game_state.set(state::AppState::INITIAL_STATE);
    });

    // ---------------------------------------------------------------------
    // Startup

    app.run();
}


// =============================================================================
// Logging & Diagnostics
// =============================================================================

pub(self) const ENABLE_BEVY_DIAGNOSTICS: bool = true;
pub(self) const DIAGNOSTICS_ENABLE_CONSOLE_OUTPUT: bool = true;
pub(self) const DIAGNOSTICS_ENABLE_FRAME_TIME_LOGGING: bool = false;
pub(self) const DIAGNOSTICS_CONSOLE_OUTPUT_INTERVAL_SECS: u64 = 2;


fn setup_logging_system() {

    let max_level = if cfg!(feature = "bevy_debug_features") {
        tracing_subscriber::filter::LevelFilter::TRACE
    } else {
        tracing_subscriber::filter::LevelFilter::INFO
    }.to_string().to_lowercase();

    let global_level = if cfg!(feature = "enable_bevy_logging") {
        tracing_subscriber::filter::LevelFilter::DEBUG
    } else {
        tracing_subscriber::filter::LevelFilter::INFO
    }.to_string().to_lowercase();

    let filter = format!("{global_level},wgpu_hal=warn,naga=info,ecsptt={max_level}");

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


fn setup_app_diagnostics(app: &mut App) {

    if ENABLE_BEVY_DIAGNOSTICS {

        if DIAGNOSTICS_ENABLE_CONSOLE_OUTPUT {
            app.add_plugins(LogDiagnosticsPlugin{
                wait_duration: Duration::from_secs(DIAGNOSTICS_CONSOLE_OUTPUT_INTERVAL_SECS),
                filter: Some(bevy::platform::collections::HashSet::from([
                    DiagnosticPath::new("fps"),
                    DiagnosticPath::new("frame_time"),
                ])),
                ..default()
            });
        }

        if DIAGNOSTICS_ENABLE_FRAME_TIME_LOGGING {
            app.add_plugins(FrameTimeDiagnosticsPlugin::default());
        }
    }
}

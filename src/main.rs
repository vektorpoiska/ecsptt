
// modules
#[path = "scenes/main_scene.rs"]               mod main_scene;
#[path = "scenes-utils/camera.rs"]             mod camera;
#[path = "scenes-utils/default_font.rs"]       mod default_font;
#[path = "scenes-utils/window_config.rs"]      mod window_config;
#[path = "scenes-utils/top_level_entities.rs"] mod top_level_entities;


// builtin
use std::time::Duration;

// external
use bevy::prelude::*;
use bevy::diagnostic::{LogDiagnosticsPlugin, FrameTimeDiagnosticsPlugin, DiagnosticPath};

// local
use main_scene::{setup_entities, handle_input};
use window_config::WindowConfigLocalPlugin;
use camera::CameraLocalPlugin;
use default_font::DefaultFontLocalPlugin;
use top_level_entities::TopLevelEntitiesLocalPlugin;
pub use top_level_entities::{TopLevelEntities, AppTypeRegistry};


// TODO: implementar sistema de gerenciamento de cenas mudanças de estado
//       TODO: Implementar sistema de estados primitivos/de alto nível, usar o estado para desativar sistemas desnecessários.
//       TODO: Implementar estado da dela inicial, apenas com um texto indicando qual tecla deve ser pressionada para ir em frente
//       TODO: Expandir e adaptar o sistema de entidades-bloco atual, adicionando nesse "estado principal" do app um sistema de pause, com um popup visível e o congelamento das cenas durante esse estado
//       TODO: Implementar sistema de stack de estados, com uma stack global dos estados atuais, diretamente ligado a um sistema para enviar eventos para as entidades topo sobre a mudança de estado(ou talvez só a que representava o topo anterior do estado)



pub(self) const ENABLE_BEVY_DIAGNOSTICS: bool = true;
pub(self) const DIAGNOSTICS_ENABLE_CONSOLE_OUTPUT: bool = true;
pub(self) const DIAGNOSTICS_ENABLE_FRAME_TIME_LOGGING: bool = false;
pub(self) const DIAGNOSTICS_CONSOLE_OUTPUT_INTERVAL_SECS: u64 = 2;

fn main() {

    setup_logging_system();
    let mut app = App::new();

    
    // ---------------------------------------------------------------------
    // Plugins

    app.add_plugins(DefaultPlugins.build()
        .disable::<bevy::log::LogPlugin>()
        .set::<AssetPlugin>(AssetPlugin { watch_for_changes_override: Some(false), ..default() })
        .set::<WindowPlugin>(WindowConfigLocalPlugin::gen_window_plugin_config())
    );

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


    // ---------------------------------------------------------------------
    // Local Plugins

    app.add_plugins(TopLevelEntitiesLocalPlugin);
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
// App State
// ============================================================================= 

#[derive(Component, Reflect, Default, Debug)]
#[component(immutable)]
pub struct AppEntity;


#[derive(Component, Reflect, Debug)]
#[require(AppEntity)]
pub struct AppChildOf { pub parent: Entity }
impl AppChildOf { 

    pub fn new(entity: Entity) -> Self { 
        Self{ parent: entity } 
    }
}


// =============================================================================
// Logging
// =============================================================================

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


// =============================================================================
// Debugging
// ============================================================================= 

#[allow(unused)]
fn debug_world_state(app: &mut App) {

    let mut data: Vec<(String, Vec<bevy::ecs::component::ComponentId>)> = vec![];
    let mut query = app.world_mut().query::<EntityRef>();
    for entity_ref in query.iter(app.world_mut()) {

        let name = entity_ref.get::<Name>().map(|n| n.as_str()).unwrap_or("<No name>");
        let parent = entity_ref.get::<ChildOf>().map(|p| format!("{:?}", p)).unwrap_or("<No parent>".into());

        let cpnt_ids = entity_ref.archetype().components().to_vec();
        let desc = format!("Entity id: {:<5} parent: {:<12} name: {}",
            format!("{:?},",entity_ref.id()),
            format!("{parent},"),
            format!("{name},"),
        );

        data.push((desc, cpnt_ids));
    }

    for (desc, cpnt_ids) in data {

        debug!("{}", desc);
        for cpnt_id in cpnt_ids {
            let info = app.world().components().get_info(cpnt_id).expect(&format!("Failed to get component info, component id: {:?}", cpnt_id));
            debug!("\t- Id: {:<4} Name: {}", format!("{},", cpnt_id.index()), info.name())
        }
    }

    debug!("Listing the world observers:");
    let mut query = app.world_mut().query::<&Observer>();
    for observer in query.iter(app.world()) {
        let descriptor = observer.descriptor();
        debug!("\tObserver name: {}", observer.system_name());
        debug!("\t\t- Event keys:\t{:?}", descriptor.event_keys());
        debug!("\t\t- Components:\t{:?}", descriptor.components());
        debug!("\t\t- Entities:\t{:?}", descriptor.entities());
    }
}


// external
use bevy::prelude::*;

// local
pub use crate::top_level_entities::*;


// =============================================================================
// App component tags
// ============================================================================= 

#[derive(Component, Reflect, Default, Debug, Clone)]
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
// App Major States
// =============================================================================

#[derive(Eq, PartialEq, Hash, Debug, Clone, Default, States)]
pub enum AppState {

    #[default]
    AppStartup, // Not a real state, only exists so that the plugins can setup 
                // the app before the real initial state starts setting up the 
                // game scenes.

    MenuScreen,
    MainScreen,
    ExitScreen,
}

impl AppState {
    pub const INITIAL_STATE: AppState = AppState::MainScreen;
}

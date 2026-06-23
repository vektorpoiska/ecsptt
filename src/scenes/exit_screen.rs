
// external
use bevy::prelude::*;
use bevy::asset::HandleTemplate;
use bevy::text::{FontSourceTemplate, TextColor};
use bevy::color::palettes::basic::{WHITE, GRAY};

// local
use crate::state::{AppState, AppEntity};
use crate::default_font::AppDefaultFont;



const SELF_SCENE_STATE: AppState = AppState::ExitScreen;

pub struct ExitScreenPlugin;

impl Plugin for ExitScreenPlugin {

    fn build(&self, app: &mut App) {

        app.add_systems(OnEnter(SELF_SCENE_STATE), setup_scene);
        app.add_systems(Update, handle_input.run_if(in_state(SELF_SCENE_STATE)));
    }
}


// =============================================================================
// Exit screen scene entity
// ============================================================================= 

#[derive(Component, Reflect, Clone, Default)]
#[relationship_target(relationship = ExitScreenSceneChild)]
struct ExitScreenScene(Vec<Entity>);

#[derive(Component, Reflect, Clone)]
#[relationship(relationship_target = ExitScreenScene)]
struct ExitScreenSceneChild(Entity);

impl Default for ExitScreenSceneChild {
    fn default() -> Self {
        Self(Entity::PLACEHOLDER)
    }
}


// =============================================================================
// Setup scene
// =============================================================================

fn setup_scene(mut commands: Commands, dfont: Res<AppDefaultFont>) {

    let font_handle = HandleTemplate::Handle(dfont.font_handle.clone());
    let font_source = FontSourceTemplate::Handle(font_handle);

    const SCALE: f32 = 100.0;
    const INV_SCALE: f32 = 1.0 / SCALE;
    const X_SCALE_FACTOR: f32 = 6.0;
    
    commands.queue_spawn_scene(bsn!{
        #ExitScreenScene
        AppEntity
        ExitScreenScene
        DespawnOnExit::<AppState>(SELF_SCENE_STATE)
        Transform
        Visibility
        Children [
            #ExitScreenSceneWhiteSquare
            AppEntity
            Mesh2d(asset_value(Rectangle::default()))
            MeshMaterial2d::<ColorMaterial>(asset_value(Color::from(WHITE)))
            Transform { translation: Vec3::new(0.0, 0.0, -1.0), scale: Vec3{x: {SCALE * X_SCALE_FACTOR}, y: SCALE, z: SCALE} }
            Children [
                #ExitScreenSceneWhiteSquareText
                AppEntity
                Text2d::new("Press Enter to exit!")
                TextColor::from(GRAY)
                TextFont { font_size: FontSize::Px(30.0), font: font_source }
                Transform { translation: Vec3{x: 0.0, y: 0.0, z: 1.0}, scale: Vec3 { x: {INV_SCALE / X_SCALE_FACTOR}, y: INV_SCALE, z: 1.0 }}
                
            ]
        ]
    });
}

fn handle_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut app_exit_writer: MessageWriter<AppExit>
) {
    if keyboard_input.just_pressed(KeyCode::Enter) {
        app_exit_writer.write(AppExit::Success);
    }
}

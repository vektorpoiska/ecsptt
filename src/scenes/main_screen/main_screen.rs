
pub mod static_map;

// external
use bevy::prelude::*;
use bevy::color::Color;
use bevy::color::palettes::basic::{RED, GREEN, BLUE, WHITE};
use bevy::asset::HandleTemplate;
use bevy::text::FontSourceTemplate;

// local
use crate::state::{AppState, AppEntity};
use crate::default_font::AppDefaultFont;



const SELF_SCENE_STATE: AppState = AppState::MainScreen;

pub struct MainScreenPlugin;

impl Plugin for MainScreenPlugin {

    fn build(&self, app: &mut App) {

        if app.is_plugin_added::<static_map::StaticMap>() == false {
            app.add_plugins(static_map::StaticMap);
        }
        
        app.add_systems(OnEnter(SELF_SCENE_STATE), setup_scene);
        app.add_systems(Update,
            (handle_square_input, handle_state_change_input)
                .run_if(in_state(SELF_SCENE_STATE)
        ));
    }
}


// =============================================================================
// Main screen scene entity and child entity tag
// ============================================================================= 

#[derive(Component, Reflect, Default, Clone)]
#[relationship_target(relationship = MainScreenSceneChild)]
struct MainScreenScene(Vec<Entity>);

#[derive(Component, Reflect)]
#[relationship(relationship_target = MainScreenScene)]
struct MainScreenSceneChild(Entity);


// =============================================================================
// Square implementation
// ============================================================================= 


// ---------------------------------------------------------------------
// Identifiers and markers

#[derive(Debug, strum::Display)]
enum SquareColor {
    Red, Green, Blue,
}

#[derive(Component, Reflect, Clone, Default)]
struct RedSquare;

#[derive(Component, Reflect, Clone, Default)]
struct GreenSquare;

#[derive(Component, Reflect, Clone, Default)]
struct BlueSquare;


// ---------------------------------------------------------------------
// Square

#[derive(Component, Reflect, Default, Clone)]
struct Square;

#[derive(Debug)]
struct SquareProps {
    color: SquareColor,
    position: Vec2,
    depth: f32,
}

impl SquareProps { pub fn new(color: SquareColor, position: Vec2, depth: f32) -> Self { Self{ color, position, depth} } }


impl Square {

    const SCALE: f32 = 100.0;

    pub fn build(props: SquareProps, d_font: Res<AppDefaultFont>) -> impl Scene {

        let (color_marker, square_color): (Box<dyn Scene>, Srgba) = match props.color {
            SquareColor::Red   => (Box::new(bsn!{RedSquare}), RED),
            SquareColor::Green => (Box::new(bsn!{GreenSquare}), GREEN),
            SquareColor::Blue  => (Box::new(bsn!{BlueSquare}), BLUE),
        };

        let square_transform = Transform::from_translation(props.position.extend(props.depth))
            .with_scale(Vec3::splat(Self::SCALE).with_z(1.0));

        let square_text_transform = Transform::from_translation(Vec3::ZERO.with_z(1.0))
            .with_scale(Vec3::splat(1.0 / Self::SCALE).xy().extend(1.0));

        let font_handle = HandleTemplate::Handle(d_font.font_handle.clone());
        let font_source = FontSourceTemplate::Handle(font_handle);

        
        return bsn!{
        
            AppEntity
            
            Name(format!("Square({})", props.color))
            Square       // Entity Tag
            color_marker // Square Color Tag
            
            Mesh2d(asset_value(Rectangle::default()))
            MeshMaterial2d::<ColorMaterial>(asset_value(Color::from(square_color)))
            Transform::from(square_transform)
        
            Children [
                AppEntity

                Name(format!("SquareText(for {} Square)", props.color))
                SquareText // Entity Tag
        
                Text2d::new(format!("{}", props.depth))
                TextColor::from(WHITE)
                TextFont { font_size: FontSize::Px(60.0), font: font_source }
                Transform::from(square_text_transform)
            ]
        
        };
    }
}

// ---------------------------------------------------------------------
// Square text

#[derive(Component, Reflect, Default, Clone)]
struct SquareText;


// =============================================================================
// Scene setup
// ============================================================================= 

fn setup_scene(mut cmd: Commands, d_font: Res<AppDefaultFont>) {

    cmd.queue_spawn_scene(bsn!{
        
        AppEntity
        
        #MainScreenScene
        MainScreenScene
        DespawnOnExit::<AppState>(SELF_SCENE_STATE)

        Transform Visibility
        Children [
            ({
                Square::build(
                    SquareProps::new(
                        SquareColor::Red,
                        Vec2::new(0.0, 0.0), 
                        -12.0f32
                    ),
                    Res::clone(&d_font)
                )
            }),
            ({
                Square::build(
                    SquareProps::new(
                        SquareColor::Green,
                        Vec2::new(-75.0, -75.0),
                        -14.0f32
                    ),
                    Res::clone(&d_font)
                )
            }),
            ({
                Square::build(
                    SquareProps::new(
                        SquareColor::Blue,
                        Vec2::new(75.0, 75.0),
                        -10.0f32
                    ),
                    Res::clone(&d_font)
                )
            })
        ]
    });
}


// =============================================================================
// Input Handling
// ============================================================================= 

fn handle_square_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut transform: Single<&mut Transform, With<RedSquare>>,
) {
    
    let keyboard_input = keyboard_input.into_inner();
    if keyboard_input.get_just_pressed().len() == 0 {
        return;
    }
    
    match keyboard_input.get_just_pressed().next().unwrap() {
        KeyCode::ArrowUp => transform.translation.z += 1.0,
        KeyCode::ArrowDown => transform.translation.z += -1.0,
        _ => return,
    };

    debug!("current red square z: {}", transform.translation.z);
}

fn handle_state_change_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut game_state: ResMut<NextState<AppState>>
) {
    if keyboard_input.just_pressed(KeyCode::Backspace) {
        warn!("changing state to exit screen");
        game_state.set(AppState::ExitScreen);
    }
}

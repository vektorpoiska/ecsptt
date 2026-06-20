
// external
use bevy::prelude::*;
use bevy::color::Color;
use bevy::color::palettes::basic::{RED, GREEN, BLUE};

// local
use crate::state::{AppState, AppEntity, AppChildOf};
use crate::default_font::DefaultFont;



const SELF_SCENE_STATE: AppState = AppState::MainScreen;

pub struct MainScreenPlugin;

impl Plugin for MainScreenPlugin {

    fn build(&self, app: &mut App) {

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

#[derive(Component, Reflect, Default)]
#[relationship_target(relationship = MainScreenSceneChild)]
struct MainScreenScene(Vec<Entity>);

#[derive(Component, Reflect)]
#[relationship(relationship_target = MainScreenScene)]
struct MainScreenSceneChild(Entity);


// =============================================================================
// Square Marker
// ============================================================================= 

#[derive(Component, Reflect, Clone, Copy)]
#[relationship_target(relationship = SquareText<T>)]
#[require(AppEntity)]
#[require(Name)]
#[require(Transform)]
#[require(Mesh2d)]
#[require(MeshMaterial2d<ColorMaterial>)]
struct SquareMarker<T: 'static + ?Sized + Send + Sync + Default> {
    #[relationship]
    square_text: Entity,
    _p: T,
}

impl<T: 'static + ?Sized + Send + Sync + Default> Default for SquareMarker<T> {
    fn default() -> Self {
        Self { square_text: Entity::PLACEHOLDER, _p: Default::default() }
    }
}


#[derive(Default, Reflect)]
struct RedSquareMarker;

#[derive(Default, Reflect)]
struct GreenSquareMarker;

#[derive(Default, Reflect)]
struct BlueSquareMarker;

#[derive(Debug)]
enum SquareMarkerColor {
    Red, Green, Blue,
}

// =============================================================================
// Square Text Marker
// ============================================================================= 

#[derive(Component, Reflect)]
#[relationship(relationship_target = SquareMarker<T>)]
#[require(AppEntity)]
#[require(Name)]
#[require(Transform)]
#[require(Text2d)]
#[require(TextColor)]
#[require(TextFont)]
struct SquareText<T: 'static + ?Sized + Send + Sync + Default> {
    #[relationship]
    parent: Entity,
    _p: T,
}


// =============================================================================
// Scene setup
// ============================================================================= 

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    default_font: Res<DefaultFont>,
) {

    let main_screen_scene_entity_id = commands.spawn((
        MainScreenScene::default(),
        DespawnOnExit(SELF_SCENE_STATE),
        Transform::default(), Visibility::default(),
    )).id();
    
    const SQUARE_SCALE: f32 = 100.0;
    const HALF_SQUARE_SCALE: f32 = SQUARE_SCALE / 2.0;
    const DISTANCE: f32 = 25.0;
        
    let mut spawn_square = |color: SquareMarkerColor, pos: Vec3| {

        // ---------------------------------------------------------------------
        // Build square entity
        
        let mut square_entity = commands.spawn(ChildOf(main_screen_scene_entity_id));

        // tag and name
        square_entity.insert((
            AppEntity,
            Name::new(format!("Square({:?})", color))
        ));

        // body
        square_entity.insert((
            Mesh2d(meshes.add(Rectangle::default())),
            MeshMaterial2d(materials.add(Color::from(match color {
                SquareMarkerColor::Red => RED,
                SquareMarkerColor::Blue => BLUE,
                SquareMarkerColor::Green => GREEN,
            }))),
            Transform::from_translation(pos)
                .with_scale(Vec3::splat(SQUARE_SCALE).with_z(1.0)),
        ));

        // marker
        match color {
            SquareMarkerColor::Red => square_entity.insert(SquareMarker::<RedSquareMarker>::default()),
            SquareMarkerColor::Green => square_entity.insert(SquareMarker::<GreenSquareMarker>::default()),
            SquareMarkerColor::Blue => square_entity.insert(SquareMarker::<BlueSquareMarker>::default()),
        };

        

        // ---------------------------------------------------------------------
        // Build square text entity
        
        // INFO: No need to insert the square text marker("SquareText"), it will be inserted by the 'AppChildOf' component
        let square_text_entity = (
            AppEntity,
            Name::new(format!("SquareText({:?})", color)),
            AppChildOf::new(square_entity.id()),
            Transform::from_translation(Vec3::ZERO.with_z(1.0)).with_scale(Vec3::splat(1.0 / SQUARE_SCALE).xy().extend(1.0)),
            Text2d::new(format!("{}", pos.z)),
            TextColor::WHITE,
            TextFont::default()
                .with_font_size(60.0)
                .with_font(default_font.font_handle.clone())
        );
        
        commands.spawn(square_text_entity);
    };
    
    spawn_square(SquareMarkerColor::Red, Vec3::new(0.0, 0.0, -2.0));
    spawn_square(SquareMarkerColor::Green, Vec3::new(-(HALF_SQUARE_SCALE + DISTANCE), -(HALF_SQUARE_SCALE + DISTANCE), -4.0));
    spawn_square(SquareMarkerColor::Blue, Vec3::new(HALF_SQUARE_SCALE + DISTANCE, HALF_SQUARE_SCALE + DISTANCE, 0.0));
}


// =============================================================================
// Input Handling
// ============================================================================= 

fn handle_square_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut transform: Single<&mut Transform, With<SquareMarker<RedSquareMarker>>>,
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


// external
use bevy::prelude::*;
use bevy::color::Color;
use bevy::color::palettes::basic::{RED, GREEN, BLUE};

// local
use crate::{AppComponent, AppChildOf};
use crate::default_font::DefaultFont;



// =============================================================================
// Square Marker
// ============================================================================= 

#[derive(Component, Reflect, Clone, Copy)]
#[relationship_target(relationship = SquareText<T>, linked_spawn)]
#[require(AppComponent)]
#[require(Name)]
#[require(Transform)]
#[require(Mesh2d)]
#[require(MeshMaterial2d<ColorMaterial>)]
pub struct SquareMarker<T: 'static + ?Sized + Send + Sync + Default> {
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
pub struct RedSquareMarker;

#[derive(Default, Reflect)]
pub struct GreenSquareMarker;

#[derive(Default, Reflect)]
pub struct BlueSquareMarker;

#[derive(Debug)]
enum SquareMarkerColor {
    Red, Green, Blue,
}

// =============================================================================
// Square Text Marker
// ============================================================================= 

#[derive(Component, Reflect)]
#[relationship(relationship_target = SquareMarker<T>)]
#[require(AppComponent)]
#[require(Name)]
#[require(Transform)]
#[require(Text2d)]
#[require(TextColor)]
#[require(TextFont)]
pub struct SquareText<T: 'static + ?Sized + Send + Sync + Default> {
    #[relationship]
    parent: Entity,
    _p: T,
}



pub fn setup_entities(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    default_font: Res<DefaultFont>,
) {

    const SQUARE_SCALE: f32 = 100.0;
    const HALF_SQUARE_SCALE: f32 = SQUARE_SCALE / 2.0;
    const DISTANCE: f32 = 25.0;
        
    let mut spawn_square = |color: SquareMarkerColor, pos: Vec3| {

        // ---------------------------------------------------------------------
        // Build square entity
        
        let mut square_entity = commands.spawn_empty();

        square_entity.insert((
            AppComponent,
            Name::new(format!("Square({:?})", color))
        ));
        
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

        match color {
            SquareMarkerColor::Red => square_entity.insert(SquareMarker::<RedSquareMarker>::default()),
            SquareMarkerColor::Green => square_entity.insert(SquareMarker::<GreenSquareMarker>::default()),
            SquareMarkerColor::Blue => square_entity.insert(SquareMarker::<BlueSquareMarker>::default()),
        };


        // ---------------------------------------------------------------------
        // Build square text entity
        
        // INFO: No need to insert the square text marker("SquareText"), it will be inserted by the 'AppChildOf' component
        let square_text_entity = (
            AppComponent,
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

pub fn handle_input(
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

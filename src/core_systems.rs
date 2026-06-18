
// external
use bevy::prelude::*;
use bevy::color::Color;
use bevy::color::palettes::basic::{RED, GREEN, BLUE};

// local
use crate::{AppComponent, AppChildOf};
use crate::default_font::DefaultFont;



// =============================================================================
// Entity Marker
// ============================================================================= 

#[derive(Component, Clone, Copy)]
#[relationship_target(relationship = EntityText<T>, linked_spawn)]
#[require(AppComponent)]
#[require(Name)]
#[require(Transform)]
#[require(Mesh2d)]
#[require(MeshMaterial2d<ColorMaterial>)]
pub struct EntityMarker<T: 'static + ?Sized + Send + Sync + Default> {
    #[relationship]
    entity_text: Entity,
    _p: std::marker::PhantomData<T>
}

impl<T: 'static + ?Sized + Send + Sync + Default> Default for EntityMarker<T> {
    fn default() -> Self {
        Self { entity_text: Entity::PLACEHOLDER, _p: Default::default() }
    }
}


#[derive(Default)]
pub struct RedEntityMarker;

#[derive(Default)]
pub struct GreenEntityMarker;

#[derive(Default)]
pub struct BlueEntityMarker;

#[derive(Debug)]
enum EntityMarkerId {
    Red, Green, Blue,
}

// =============================================================================
// Entity Text Child
// ============================================================================= 

#[derive(Component)]
#[relationship(relationship_target = EntityMarker<T>)]
#[require(AppComponent)]
#[require(Name)]
#[require(Transform)]
#[require(Text2d)]
#[require(TextColor)]
#[require(TextFont)]
pub struct EntityText<T: 'static + ?Sized + Send + Sync + Default> {
    #[relationship]
    parent: Entity,
    _p: std::marker::PhantomData<T>,
}



pub fn setup_entities(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    default_font: Res<DefaultFont>,
) {

    const ENTITY_SCALE: f32 = 100.0;
    const HALF_ENTITY_SCALE: f32 = ENTITY_SCALE / 2.0;
    const DISTANCE: f32 = 25.0;
        
    let mut spawn_entity = |color: EntityMarkerId, pos: Vec3| {

        // ---------------------------------------------------------------------
        // Build Entity
        
        let mut entity = commands.spawn_empty();

        entity.insert((
            AppComponent,
            Name::new(format!("Entity({:?})", color))
        ));
        
        entity.insert((
            Mesh2d(meshes.add(Rectangle::default())),
            MeshMaterial2d(materials.add(Color::from(match color {
                EntityMarkerId::Red => RED,
                EntityMarkerId::Blue => BLUE,
                EntityMarkerId::Green => GREEN,
            }))),
            Transform::from_translation(pos)
                .with_scale(Vec3::splat(ENTITY_SCALE).with_z(1.0)),
        ));

        match color {
            EntityMarkerId::Red => entity.insert(EntityMarker::<RedEntityMarker>::default()),
            EntityMarkerId::Green => entity.insert(EntityMarker::<GreenEntityMarker>::default()),
            EntityMarkerId::Blue => entity.insert(EntityMarker::<BlueEntityMarker>::default()),
        };


        // ---------------------------------------------------------------------
        // Build entity text 
        
        // INFO: No need to insert the entity marker("EntityText"), it will be inserted by the ChildOf
        let entity_text = (
            AppComponent,
            Name::new(format!("EntityText({:?})", color)),
            AppChildOf::new(entity.id()),
            Transform::from_translation(Vec3::ZERO.with_z(1.0)).with_scale(Vec3::splat(1.0 / ENTITY_SCALE).xy().extend(1.0)),
            Text2d::new(format!("{}", pos.z)),
            TextColor::WHITE,
            TextFont::default()
                .with_font_size(60.0)
                .with_font(default_font.font_handle.clone())
        );
        
        commands.spawn(entity_text);
    };

    spawn_entity(EntityMarkerId::Red, Vec3::new(0.0, 0.0, -2.0));
    spawn_entity(EntityMarkerId::Green, Vec3::new(-(HALF_ENTITY_SCALE + DISTANCE), -(HALF_ENTITY_SCALE + DISTANCE), -4.0));
    spawn_entity(EntityMarkerId::Blue, Vec3::new(HALF_ENTITY_SCALE + DISTANCE, HALF_ENTITY_SCALE + DISTANCE, 0.0));
}




// =============================================================================
// Input Handling
// ============================================================================= 

pub fn handle_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut transform: Single<&mut Transform, With<EntityMarker<RedEntityMarker>>>,
) {
    
    let keyboard_input = keyboard_input.into_inner();
    if keyboard_input.get_just_pressed().len() == 0 {
        return;
    }
    
    match keyboard_input.get_just_pressed().next().unwrap() {
        KeyCode::ArrowUp => transform.translation.z += 1.0,
        KeyCode::ArrowDown => transform.translation.z += -1.0,
        _ => (),
    };

    debug!("current red entity z: {}", transform.translation.z);
}


// builtin
use std::collections::HashSet;

// extern
use bevy::prelude::*;
use bevy::ecs::lifecycle::HookContext;
use bevy::ecs::world::DeferredWorld;
use bevy::reflect::TypeRegistry;

// local
use crate::state::AppEntity;
use crate::state::AppChildOf;



#[derive(Resource)]
pub struct TopLevelEntities {
    states: HashSet<Entity>
}

#[derive(Resource)]
pub struct AppTypeRegistry(pub TypeRegistry);



pub(super) struct TopLevelEntitiesLocalPlugin;

impl Plugin for TopLevelEntitiesLocalPlugin {

    fn build(&self, app: &mut App) {

        // ---------------------------------------------------------------------
        // Type registry

        let mut app_type_registry = AppTypeRegistry(TypeRegistry::new());
        app_type_registry.0.register_derived_types();
        app.insert_resource(app_type_registry);

        // ---------------------------------------------------------------------
        // Top level entities management

        app.insert_resource(TopLevelEntities{ states: Default::default() });

        // AppEntity hooks
        let hooks = app.world_mut().register_component_hooks::<AppEntity>();
        hooks.on_add(handle_app_entity_on_add);
        hooks.on_remove(handle_app_entity_on_remove);

        // AppChildOf management observers
        app.add_observer(handle_childof_add_at_app_entity);
        app.add_observer(handle_childof_remove_at_app_entity);

        // ---------------------------------------------------------------------
        // App state dumping system

        use app_state_dump::{AppStateDumpSystem, app_state_dump_input_wrapper, app_state_dump};

        // add the input handler and wrapper system to the app
        app.add_systems(First, app_state_dump_input_wrapper);

        // register the internal app state dump system
        let app_state_dump_system_id = AppStateDumpSystem::new(app.register_system(app_state_dump));
        app.insert_resource(app_state_dump_system_id);
    }
}


// =============================================================================
// ChildOf observers for AppChildOf management
// ============================================================================= 

fn handle_childof_add_at_app_entity(event: On<Add, AppEntity>, mut def_world: DeferredWorld, _: Single<Entity, Without<AppChildOf>>) {

    trace!("AppChildOf observer for ChildOf ADD:\tcalled, entity: {}", display_entity(event.entity, &def_world));
    debug_assert!(def_world.get::<AppChildOf>(event.entity).is_none());

    debug!("AppChildOf observer for ChildOf ADD:\tAppChildOf added to entity({})", display_entity(event.entity, &def_world));
    def_world.commands().entity(event.entity).insert(AppChildOf);
}

fn handle_childof_remove_at_app_entity(event: On<Remove, AppEntity>, mut def_world: DeferredWorld, _: Single<Entity, With<AppChildOf>>) {

    trace!("AppChildOf observer for ChildOf REMOVE:\tcalled, entity: {}", display_entity(event.entity, &def_world));
    debug_assert!(def_world.get::<AppChildOf>(event.entity).is_some());

    debug!("AppChildOf observer for ChildOf REMOVE:\tremoving AppChildOf from the entity({})", display_entity(event.entity, &def_world));
    def_world.commands().entity(event.entity).try_remove::<AppChildOf>();
}

// =============================================================================
// AppEntity handlers
// =============================================================================

fn handle_app_entity_on_add(mut def_world: DeferredWorld, ctx: HookContext) {

    trace!("AppEntity ON_INSERT hook:\tcalled, entity: {}", display_entity(ctx.entity, &def_world));

    let (has_child_of, entity) = if let Some(d) = def_world.get::<ChildOf>(ctx.entity) {
        (true, Some(d.0))
    } else { (false, None) };

    // if the entity have a ChildOf, we need to insert an AppChildOf if it does not exists
    if has_child_of && (def_world.get::<AppChildOf>(ctx.entity).is_none()) {
        trace!("AppEntity ON_INSERT hook:\tentity({}) has an ChildOf component but not an AppChildOf one, adding it...", display_entity(ctx.entity, &def_world));
        def_world.commands().entity(ctx.entity).insert(AppChildOf);
    }
    
    // if the entity already parent, nothing needs to be done
    if has_child_of {
        debug!("AppEntity ON_INSERT hook:\tentity({}) has a parent({})",
            display_entity(ctx.entity, &def_world),
            display_entity(entity.unwrap(), &def_world)
        );
        return;
    }

    // add the entity to the top level
    debug!("AppEntity ON_INSERT hook:\tentity({}) do not have a parent entity, adding it to the top level",
        display_entity(ctx.entity, &def_world),
    );

    let mut top_level = def_world.resource_mut::<TopLevelEntities>();

    assert!(top_level.states.contains(&ctx.entity) == false);
    top_level.states.insert(ctx.entity);

}

fn handle_app_entity_on_remove(mut def_world: DeferredWorld, ctx: HookContext) {

    let entity_repr = display_entity(ctx.entity, &def_world);
    trace!("AppEntity ON_REMOVE hook:\tcalled, entity: {entity_repr}");

    // If the entity has an AppChildOf, remove it
    if def_world.get::<AppChildOf>(ctx.entity).is_some() {
        debug!("AppEntity ON_REMOVE hook:\tAppEntity component is being removed from entity({entity_repr}). Removing the AppChildOf component that is also present");
        def_world.commands().entity(ctx.entity).try_remove::<AppChildOf>();
    }
    
    let mut top_level = def_world.resource_mut::<TopLevelEntities>();
    match top_level.states.contains(&ctx.entity) {
        true => {
            debug!("AppEntity ON_REMOVE hook:\tentity {entity_repr} will be removed from the top level");
            debug_assert!(top_level.states.remove(&ctx.entity));
        },
        false => {
            debug!("AppEntity ON_REMOVE hook:\tentity {entity_repr} was not present at the top level, no changes will be made");
        },
    };
}


// =============================================================================
// Helpers
// =============================================================================

fn display_entity(entity: Entity, def_world: &DeferredWorld) -> String {
    format!("{}(id: {:?})", get_entity_name(entity, def_world), entity)
}

fn get_entity_name<'a>(entity: Entity, def_world: &'a DeferredWorld) -> &'a str {
    def_world.get::<Name>(entity).map(|n| n.as_str()).unwrap_or("<No name component>")
}


// =============================================================================
// Debugging
// =============================================================================

mod app_state_dump {

    // builtin
    use std::path::PathBuf;
    use std::fs::File;
    use std::io::BufWriter;

    // external
    use serde::Serialize;
    use serde_json::Value;
    use bevy::ecs::component::ComponentId;
    use bevy::reflect::serde::ReflectSerializer;

    // local
    use super::*;



    type SerializeValue = Value;

    #[derive(Serialize)]
    struct AppEntityData {
        id: u64,
        name: String,
        components: Vec<AppComponentData>,
        children: Vec<AppEntityData>
    }

    #[derive(Serialize)]
    struct AppComponentData {
        id: usize,
        name: String,
        data: SerializeValue,
    }


    
    pub(super) fn app_state_dump(world: &mut World) {

        trace!("App state dump system called");
        let detailed_mode = world.resource_mut::<AppStateDumpSystem>().requested_detailed.take().expect("app_state_dump system called without the request_detailed field being set");

        let (output_writer, output_path) = create_output_file();
        debug!("App state dump detailed mode is {}, the output will be written to the file '{}'", detailed_mode, output_path.display());

        let top_level_entities_resource = world.resource::<TopLevelEntities>();
        let top_level_entities: Vec<Entity> = top_level_entities_resource.states.iter().map(|e| e.clone()).collect();

        let mut top_level_entities_data: Vec<AppEntityData> = Vec::with_capacity(top_level_entities.len());
        for entity in top_level_entities.iter() {

            let data = get_app_entity_data(*entity, detailed_mode, world);
            top_level_entities_data.push(data);
        }

        serde_json::to_writer_pretty(output_writer, &top_level_entities_data)
            .expect("Failed to write the app state to the output file");
    }

    fn get_app_entity_data(entity: Entity, detailed_mode: bool, world: &mut World) -> AppEntityData {

        let entity_ref = world.get_entity(entity)
            .expect("Failed to get entity with the given id");

        let id = entity.to_bits();
        let name = entity_ref.get::<Name>().map(|n| n.as_str()).unwrap_or("<unnamed>").to_owned();

        let components_ids = entity_ref.archetype().components().to_vec();
        let components: Vec<AppComponentData> = components_ids.into_iter().map(|id| {
            get_app_component_data(entity, id, world)
        }).collect();

        let mut children: Vec<AppEntityData> = Vec::new();
        if let Some(entity_children) = world.get::<Children>(entity) {

            let children_entities = entity_children.iter().collect::<Vec<_>>();
            children_entities.into_iter().for_each(|entity| {

                if !detailed_mode && world.get::<AppEntity>(entity).is_none() {
                    return;
                }

                children.push(get_app_entity_data(entity, detailed_mode, world))
            });
        }

        return AppEntityData{
            id,
            name,
            components,
            children,
        }
    }

    fn get_app_component_data(entity: Entity, component_id: ComponentId, world: &mut World) -> AppComponentData {

        let component_info = world.components().get_info(component_id).expect("Failed to get component info");
        let type_id = component_info.type_id().expect("Failed to get component type id from component info");
        let name = format!("{}", component_info.name());

        let failed_reflection = || {
            warn!("Failed to get component value reflection");
            serde_json::to_value("<non_reflectable_or_unregistered_component>").unwrap()
        };

        let data;
        let app_type_registry = world.resource::<AppTypeRegistry>();
        if let Ok(reflection) = world.get_reflect(entity, type_id) {
            let reflect_serializer = ReflectSerializer::new(reflection, &app_type_registry.0);
            data = serde_json::to_value(reflect_serializer).unwrap_or_else(|_| failed_reflection())
        }
        else {
            data = failed_reflection();
        }

        return AppComponentData{
            id: component_id.index(),
            name,
            data,
        };
    }

    fn create_output_file() -> (BufWriter<File>, PathBuf) {

        let filename = PathBuf::from(format!("app_state_{}.json", chrono::Local::now().format("%H-%M-%S")));
        let file = File::create_new(&filename).expect("Failed to create app state dump output file");
        let writer = BufWriter::new(file);

        return (writer, filename);
    }


    // =============================================================================
    // System wrapper and input handling
    // =============================================================================

    #[derive(Resource)]
    pub struct AppStateDumpSystem {
        pub system_id: bevy::ecs::system::SystemId,
        requested_detailed: Option<bool>,
    }

    impl AppStateDumpSystem {
        pub fn new(system_id: bevy::ecs::system::SystemId) -> Self {
            return Self{
                system_id,
                requested_detailed: None,
            }
        }
    }


    pub(super) fn app_state_dump_input_wrapper(keyboard_input: Res<ButtonInput<KeyCode>>, mut app_state_dump_system_res: ResMut<AppStateDumpSystem>, mut cmd: Commands) {

        const TRIGGER_KEYCODE: KeyCode = KeyCode::F1;
        const DETAILED_MODE_KEYCODE: KeyCode = KeyCode::ShiftLeft;

        if keyboard_input.just_pressed(TRIGGER_KEYCODE) == false {
            return;
        }
        trace!("App state dump input wrapper system called");

        let detailed = keyboard_input.pressed(DETAILED_MODE_KEYCODE);
        app_state_dump_system_res.requested_detailed = Some(detailed);
        
        cmd.run_system(app_state_dump_system_res.system_id);
    }
}

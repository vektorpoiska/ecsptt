
// builtin
use std::collections::HashSet;

// extern
use bevy::prelude::*;
use bevy::ecs::lifecycle::HookContext;
use bevy::ecs::world::DeferredWorld;

// local
use crate::AppComponent;
use crate::AppChildOf;



#[derive(Resource)]
pub struct TopLevelEntities {
    states: HashSet<Entity>
}


pub struct TopLevelEntitiesLocalPlugin;

impl Plugin for TopLevelEntitiesLocalPlugin {

    fn build(&self, app: &mut App) {

        app.insert_resource(TopLevelEntities{ states: Default::default() });

        // ---------------------------------------------------------------------
        // AppComponent hooks
        let hooks = app.world_mut().register_component_hooks::<AppComponent>();
        hooks.on_insert(handle_app_component_on_insert);
        hooks.on_remove(handle_app_component_on_remove);


        // ---------------------------------------------------------------------
        // AppChildOf hooks
        let hooks = app.world_mut().register_component_hooks::<AppChildOf>();
        hooks.on_add(handle_app_child_of_on_add);
        hooks.on_remove(handle_app_child_of_on_remove);
    }   
}

// TODO: verificar se é possível detectar um processo de despawn, e nesse caso, não remover a entidade do top level na remoção do AppChildOf

// =============================================================================
// AppChildOf handlers
// ============================================================================= 

fn handle_app_child_of_on_add(mut def_world: DeferredWorld, ctx: HookContext) {

    trace!("AppChildOf ON_ADD hook called, entity: {}", display_entity(ctx.entity, &def_world));


    // ---------------------------------------------------------------------
    // Component constructor

    let entity_parent = def_world.get::<AppChildOf>(ctx.entity).expect("Failed to get AppChildOf from ON_ADD hook").parent;
    def_world.commands().entity(ctx.entity).insert(ChildOf(entity_parent));

    
    // ---------------------------------------------------------------------
    // Top Level Management
    
    let mut top_level = def_world.get_resource_mut::<TopLevelEntities>()
        .expect("Failed to get the TopLevelEntitiesResource");

    match top_level.states.remove(&ctx.entity) {
        true => debug!("AppChildOf ON_ADD hook, entity {} removed from the top level", display_entity(ctx.entity, &def_world)),
        false => debug!("AppChildOf ON_ADD hook, entity {} was not present at the top level, no changes were made", display_entity(ctx.entity, &def_world)),
    };
}

fn handle_app_child_of_on_remove(mut def_world: DeferredWorld, ctx: HookContext) {

    trace!("AppChildOf ON_REMOVE hook called, entity: {}", display_entity(ctx.entity, &def_world));
    debug!("AppChildOf ON_REMOVE hook, entity {} lost its AppChildOf, adding it to the list of top level entities", display_entity(ctx.entity, &def_world));

    let mut top_level = def_world.get_resource_mut::<TopLevelEntities>()
        .expect("Failed to get the TopLevelEntitiesResource");
    assert!(top_level.states.contains(&ctx.entity) == false);
    top_level.states.insert(ctx.entity);
}


// =============================================================================
// AppComponent handlers
// ============================================================================= 

fn handle_app_component_on_insert(mut def_world: DeferredWorld, ctx: HookContext) {
    
    trace!("AppComponent ON_INSERT hook called, entity: {}", display_entity(ctx.entity, &def_world));

    // if the entity already have a AppChildOf, nothing needs to be done
    if let Some(app_child_of) = def_world.get::<AppChildOf>(ctx.entity) {
        debug!("AppComponent ON_INSERT hook, entity({}) has a parent({})",
            display_entity(ctx.entity, &def_world),
            display_entity(app_child_of.parent, &def_world)
        );
        return;
    }

    // add the entity to the top level
    debug!("AppComponent ON_INSERT hook, entity({}) do not have a parent entity, adding it to the top level",
        display_entity(ctx.entity, &def_world),
    );

    let mut top_level = def_world.get_resource_mut::<TopLevelEntities>()
        .expect("Failed to get the TopLevelEntitiesResource");

    assert!(top_level.states.contains(&ctx.entity) == false);
    top_level.states.insert(ctx.entity);
    
}

fn handle_app_component_on_remove(mut def_world: DeferredWorld, ctx: HookContext) {

    trace!("AppComponent ON_REMOVE hook called, entity: {}", display_entity(ctx.entity, &def_world));

    let mut top_level = def_world.get_resource_mut::<TopLevelEntities>()
        .expect("Failed to get the TopLevelEntitiesResource");

    match top_level.states.remove(&ctx.entity) {
        true => debug!("AppComponent ON_REMOVE hook, entity {} removed from the top level", display_entity(ctx.entity, &def_world)),
        false => debug!("AppComponent ON_REMOVE hook, entity {} was not present at the top level, no changes were made", display_entity(ctx.entity, &def_world)),
    }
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

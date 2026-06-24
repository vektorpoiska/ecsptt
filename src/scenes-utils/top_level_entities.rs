
// builtin
use std::collections::HashSet;

// extern
use bevy::prelude::*;
use bevy::ecs::lifecycle::HookContext;
use bevy::ecs::world::DeferredWorld;

// local
use crate::state::AppEntity;
use crate::state::AppChildOf;



#[derive(Resource)]
pub struct TopLevelEntities {
    pub states: HashSet<Entity>
}


pub(super) struct TopLevelEntitiesLocalPlugin;

impl Plugin for TopLevelEntitiesLocalPlugin {

    fn build(&self, app: &mut App) {

        app.insert_resource(TopLevelEntities{ states: Default::default() });

        // AppEntity hooks
        let hooks = app.world_mut().register_component_hooks::<AppEntity>();
        hooks.on_add(handle_app_entity_on_add);
        hooks.on_remove(handle_app_entity_on_remove);

        // AppChildOf management observers
        app.add_observer(handle_childof_add_at_app_entity);
        app.add_observer(handle_childof_remove_at_app_entity);
    }
}


// =============================================================================
// ChildOf observers for AppChildOf management
// ============================================================================= 

fn handle_childof_add_at_app_entity(event: On<Add, AppEntity>, mut def_world: DeferredWorld, _: Single<Entity, Without<AppChildOf>>) {

    trace!("AppChildOf observer for ChildOf ADD:\tcalled, entity: {}", display_entity(event.entity, &def_world));
    debug_assert!(def_world.get::<AppChildOf>(event.entity).is_none());

    trace!("AppChildOf observer for ChildOf ADD:\tAppChildOf added to entity({})", display_entity(event.entity, &def_world));
    def_world.commands().entity(event.entity).insert(AppChildOf);
}

fn handle_childof_remove_at_app_entity(event: On<Remove, AppEntity>, mut def_world: DeferredWorld, _: Single<Entity, With<AppChildOf>>) {

    trace!("AppChildOf observer for ChildOf REMOVE:\tcalled, entity: {}", display_entity(event.entity, &def_world));
    debug_assert!(def_world.get::<AppChildOf>(event.entity).is_some());

    trace!("AppChildOf observer for ChildOf REMOVE:\tremoving AppChildOf from the entity({})", display_entity(event.entity, &def_world));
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
        trace!("AppEntity ON_INSERT hook:\tentity({}) has a parent({})",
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
            trace!("AppEntity ON_REMOVE hook:\tentity {entity_repr} was not present at the top level, no changes will be made");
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

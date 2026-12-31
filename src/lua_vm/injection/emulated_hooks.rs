//! Emulated C++ side hooks for Lua script

use mlua::{Function, Lua};

use crate::lua_vm::injection::PreloadPatcher;
use crate::lua_vm::tracker::Tracker;
use crate::utils::call_graph::stack_frames::{
    ProjectileSpawnStackFrame, ProjectileStackFrame, ProjectileStateGroupStackFrame,
    ProjectileStateStackFrame,
};
use crate::utils::table::shot_state::ShotState;

pub struct EmulatedCallbackHooks {
    hooks: Vec<(&'static str, Function)>,
}

fn register_gun_action_impl(tracker: &Tracker, _: &Lua, gun_action: ShotState) -> mlua::Result<()> {
    log::debug!("CB RegisterGunAction: gun action registration: {gun_action:#?}");
    log::info!(
        "Trace: gun action {} submitted (projectile damage: {}).",
        gun_action.action_id,
        gun_action.damage_projectile_add
    );

    let _ = tracker
        .get_projectile_stack_tracker()
        .push(ProjectileStackFrame::ProjectileState(
            ProjectileStateStackFrame {
                shot_state: gun_action,
            },
        ));
    Ok(())
}

fn register_gun_shot_effects(_: &Lua, recoil_knockback: i32) -> mlua::Result<()> {
    log::info!(
        "CB RegisterGunShotEffects: gun shot effects with knockback {} submitted",
        recoil_knockback
    );
    Ok(())
}

/// Functionality of this method is currently unknown. API reference is empty.
fn set_projectile_configs_impl(_: &Tracker, lua: &Lua, _: ()) -> mlua::Result<()> {
    log::trace!("CB SetProjectileConfigs: projectile configs set.");

    Ok(())
}

fn begin_projectile_impl(tracker: &Tracker, _: &Lua, id: String) -> mlua::Result<()> {
    log::trace!("Callback: projectile {} has begun.", id);
    unsafe {
        tracker
            .get_projectile_stack_tracker()
            .push_raw(ProjectileStackFrame::ProjectileSpawn(
                ProjectileSpawnStackFrame { file: id },
            ));
    }
    Ok(())
}

fn end_projectile_impl(tracker: &Tracker, _: &Lua, _: ()) -> mlua::Result<()> {
    log::trace!("Callback: projectile ended.");
    tracker
        .get_projectile_stack_tracker()
        .pop_with(|frame| assert!(matches!(frame, ProjectileStackFrame::ProjectileSpawn(..))));
    Ok(())
}

fn begin_trigger_timer_impl(tracker: &Tracker, _: &Lua, frames: i64) -> mlua::Result<()> {
    log::trace!("Callback: timer trigger ({} frames) has begun.", frames);
    unsafe {
        tracker.get_projectile_stack_tracker().push_raw(
            ProjectileStackFrame::ProjectileStateGroup(
                ProjectileStateGroupStackFrame::TriggerTimer(frames),
            ),
        );
    }
    Ok(())
}

fn begin_trigger_hit_world_impl(tracker: &Tracker, _: &Lua, _: ()) -> mlua::Result<()> {
    log::trace!("Callback: trigger on hit has begun.");
    unsafe {
        tracker.get_projectile_stack_tracker().push_raw(
            ProjectileStackFrame::ProjectileStateGroup(
                ProjectileStateGroupStackFrame::TriggerHitWorld,
            ),
        );
    }
    Ok(())
}

fn begin_trigger_death_impl(tracker: &Tracker, _: &Lua, _: ()) -> mlua::Result<()> {
    log::trace!("Callback: death trigger has begun.");
    unsafe {
        tracker.get_projectile_stack_tracker().push_raw(
            ProjectileStackFrame::ProjectileStateGroup(
                ProjectileStateGroupStackFrame::TriggerDeath,
            ),
        );
    }
    Ok(())
}

fn end_trigger_impl(tracker: &Tracker, _: &Lua, _: ()) -> mlua::Result<()> {
    log::trace!("Callback: trigger ended.");
    tracker.get_projectile_stack_tracker().pop_with(|frame| {
        assert!(matches!(
            frame,
            ProjectileStackFrame::ProjectileStateGroup(..)
        ))
    });
    Ok(())
}

fn action_uses_remaining_changed(
    _: &Lua,
    (inventoryitem_id, uses_remaining): (i64, i64),
) -> mlua::Result<bool> {
    /* TODO: actually emulate remaining charges
     *
     * Currently all appereances follows the pattern:
     * ```lua
     * local reduce_uses = ActionUsesRemainingChanged( data.inventoryitem_id, data.uses_remaining )
     * if not reduce_uses then
     *     data.uses_remaining = data.uses_remaining + 1 -- cancel the reduction
     * end
     * ```
     * This function may not be very important.
     */
    log::info!(
        "CB ActionUsesRemainingChanged: attempted to set remaining uses of item {} to {}",
        inventoryitem_id,
        uses_remaining
    );
    Ok(false)
}

macro_rules! generate_callback {
    ($context:ident; $callback_name:literal ; [$($args:tt)+] ; [$($log_args:tt)+]) => {
        (
            $callback_name,
            $context.create_function(|_, $($args)*| {
                log::info!("CB {}: {}", $callback_name, format!($($log_args)*));
                Ok(())
            })?
        )
    };
    ($context:ident; $callback_name:literal; $interceptor:ident) => {
        (
            $callback_name,
            $context.create_function($interceptor)?
        )
    };
}

impl EmulatedCallbackHooks {
    pub fn try_new(context: &Lua, tracker: &Tracker) -> Result<Self, anyhow::Error> {
        let tracker_move = tracker.clone();
        let register_gun_action = move |lua: &Lua, gun_action: ShotState| {
            register_gun_action_impl(&tracker_move, lua, gun_action)
        };

        let tracker_move = tracker.clone();
        let set_projectile_configs =
            move |lua: &Lua, _: ()| set_projectile_configs_impl(&tracker_move, lua, ());

        let tracker_move = tracker.clone();
        let begin_projectile =
            move |lua: &Lua, id: String| begin_projectile_impl(&tracker_move, lua, id);

        let tracker_move = tracker.clone();
        let end_projectile = move |lua: &Lua, _: ()| end_projectile_impl(&tracker_move, lua, ());

        let tracker_move = tracker.clone();
        let begin_trigger_timer =
            move |lua: &Lua, frames: i64| begin_trigger_timer_impl(&tracker_move, lua, frames);

        let tracker_move = tracker.clone();
        let begin_trigger_hit_world =
            move |lua: &Lua, _: ()| begin_trigger_hit_world_impl(&tracker_move, lua, ());

        let tracker_move = tracker.clone();
        let begin_trigger_death =
            move |lua: &Lua, _: ()| begin_trigger_death_impl(&tracker_move, lua, ());

        let tracker_move = tracker.clone();
        let end_trigger = move |lua: &Lua, _: ()| end_trigger_impl(&tracker_move, lua, ());

        let hooks = vec![
            generate_callback!(
                context;
                "OnActionPlayed";
                [id: String];
                ["Callback: action {} is played.", id]
            ),
            generate_callback!(
                context;
                "OnNotEnoughManaForAction";
                [_: ()];
                ["Callback: action aborted due to insufficient mana."]
            ),
            generate_callback!(
                context;
                "ActionUsed";
                [inventory_id: String];
                ["Callback: action {} has been used.", inventory_id]
            ),
            generate_callback!(
                context;
                "LogAction";                // Used only when `use_game_log` is set to true
                [action_name: String];
                ["Callback: action {} logged.", action_name]
            ),
            generate_callback!(
                context;
                "StartReload";
                [current_reload_time: i64];
                ["Callback: reloading for {} frames.", current_reload_time]
            ),
            generate_callback!(context; "RegisterGunShotEffects"; register_gun_shot_effects),
            generate_callback!(context; "ActionUsesRemainingChanged"; action_uses_remaining_changed),
            (
                "SetProjectileConfigs",
                context.create_function(set_projectile_configs)?,
            ),
            (
                "RegisterGunAction",
                context.create_function(register_gun_action)?,
            ),
            (
                "BeginProjectile",
                context.create_function(begin_projectile)?,
            ),
            ("EndProjectile", context.create_function(end_projectile)?),
            (
                "BeginTriggerTimer",
                context.create_function(begin_trigger_timer)?,
            ),
            (
                "BeginTriggerHitWorld",
                context.create_function(begin_trigger_hit_world)?,
            ),
            (
                "BeginTriggerDeath",
                context.create_function(begin_trigger_death)?,
            ),
            ("EndTrigger", context.create_function(end_trigger)?),
        ];
        Ok(Self { hooks })
    }
}

impl PreloadPatcher for EmulatedCallbackHooks {
    fn patch(&self, ctx: &mlua::prelude::LuaTable) -> Result<(), anyhow::Error> {
        for (name, func) in self.hooks.iter() {
            ctx.set(*name, func)?;
        }

        Ok(())
    }
}

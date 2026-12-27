//! Emulated C++ side hooks for Lua script


use mlua::{Function, Lua};

use crate::lua_vm::injection::PreloadPatcher;
use crate::lua_vm::table::gun_action::{self, GunAction};

pub struct EmulatedCallbackHooks {
    hooks: Vec<(&'static str, Function)>
}

fn register_gun_action(_: &Lua, gun_action: GunAction) -> mlua::Result<()> {
    log::debug!("CB RegisterGunAction: gun action registration: {gun_action:#?}");
    log::info!(
        "Trace: gun action {} submitted (projectile damage: {}).",
        gun_action.action_id,
        gun_action.damage_projectile_add
    );
    Ok(())
}

fn register_gun_shot_effects(_: &Lua, recoil_knockback: i32) -> mlua::Result<()> {
    log::info!("CB RegisterGunShotEffects: gun shot effects with knockback {} submitted", recoil_knockback);
    Ok(())
}

/// Functionality of this method is currently unknown. API reference is empty.
fn set_projectile_configs(_: &Lua, _: ()) -> mlua::Result<()> {
    log::trace!("CB SetProjectileConfigs: projectile configs set.");
    Ok(())
}

fn action_uses_remaining_changed(
    _: &Lua,
    (inventoryitem_id, uses_remaining): (i64, i64)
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
    log::info!("CB ActionUsesRemainingChanged: attempted to set remaining uses of item {} to {}", inventoryitem_id, uses_remaining);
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
    pub fn try_new(context: &Lua) -> Result<Self, anyhow::Error> {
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
                "BeginProjectile";
                [id: String];
                ["Callback: projectile {} has begun.", id]
            ),
            generate_callback!(
                context;
                "EndProjectile";
                [_: ()];
                ["Callback: projectile ended."]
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
            // Triggers
            generate_callback!(
                context;
                "BeginTriggerTimer";
                [frames: i64];
                ["Callback: timer trigger ({} frames) has begun.", frames]
            ),
            generate_callback!(
                context;
                "BeginTriggerHitWorld";
                [_: ()];
                ["Callback: trigger has begun."]
            ),
            generate_callback!(
                context;
                "BeginTriggerDeath";
                [_: ()];
                ["Callback: death trigger has begun."]
            ),
            generate_callback!(
                context;
                "EndTrigger";
                [_: ()];
                ["Callback: trigger ended."]
            ),
            generate_callback!(context; "RegisterGunAction"; register_gun_action),
            generate_callback!(context; "RegisterGunShotEffects"; register_gun_shot_effects),
            generate_callback!(context; "SetProjectileConfigs"; set_projectile_configs),
            generate_callback!(context; "ActionUsesRemainingChanged"; action_uses_remaining_changed),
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

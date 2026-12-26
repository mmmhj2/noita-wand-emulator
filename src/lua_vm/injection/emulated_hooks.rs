//! Emulated C++ side hooks for Lua script

use std::collections::HashMap;

use mlua::{Function, Lua, Value, Variadic};

use crate::lua_vm::injection::PreloadPatcher;
use crate::lua_vm::table::gun_action::{self, GunAction};

pub struct EmulatedHooks {
    hooks: HashMap<String, Function>
}

fn register_gun_action(_: &Lua, gun_action: GunAction) -> mlua::Result<()> {
    log::debug!("Trace: gun action registration: {gun_action:#?}");
    log::info!(
        "Trace: gun action {} submitted (projectile damage: {}).",
        gun_action.action_id,
        gun_action.damage_projectile_add
    );
    Ok(())
}

fn register_gun_shot_effects(_: &Lua, recoil_knockback: i32) -> mlua::Result<()> {
    log::info!("Trace: gun shot effects with knockback {} submitted", recoil_knockback);
    Ok(())
}

/// Functionality of this method is currently unknown. API reference is empty.
fn set_projectile_configs(_: &Lua, _: ()) -> mlua::Result<()> {
    log::trace!("Trace: projectile configs set.");
    Ok(())
}

impl EmulatedHooks {
    pub fn try_new(context: &Lua) -> Result<Self, anyhow::Error> {
        let mut hooks = HashMap::new();

        hooks.insert("OnActionPlayed".to_string(), context.create_function(|_, id: String| {
            log::info!("Trace: action {} is played.", id);
            Ok(())
        })?);
        hooks.insert("BeginProjectile".to_string(), context.create_function(|_, id: String| {
            log::info!("Trace: projectile {} has begun.", id);
            Ok(())
        })?);
        hooks.insert("EndProjectile".to_string(), context.create_function(|_, _: ()| {
            log::info!("Trace: projectile ended.");
            Ok(())
        })?);
        hooks.insert("ActionUsed".to_string(), context.create_function(|_, inventory_id: String| {
            log::info!("Trace: action {} has been used.", inventory_id);
            Ok(())
        })?);
        hooks.insert("StartReload".to_string(), context.create_function(|_, current_reload_time: i64| {
            log::info!("Trace: reloading for {} frames.", current_reload_time);
            Ok(())
        })?);

        // Triggers
        hooks.insert("BeginTriggerTimer".to_string(), context.create_function(|_, frames: i64| {
            log::info!("Trace: timer trigger ({} frames) has begun.", frames);
            Ok(())
        })?);
        hooks.insert("BeginTriggerHitWorld".to_string(), context.create_function(|_, _: ()| {
            log::info!("Trace: trigger has begun.");
            Ok(())
        })?);
        hooks.insert("BeginTriggerDeath".to_string(), context.create_function(|_, _: ()| {
            log::info!("Trace: death trigger has begun.");
            Ok(())
        })?);
        hooks.insert("EndTrigger".to_string(), context.create_function(|_, _: ()| {
            log::info!("Trace: trigger ended.");
            Ok(())
        })?);
        

        hooks.insert("RegisterGunAction".to_string(), context.create_function(register_gun_action)?);
        hooks.insert("RegisterGunShotEffects".to_string(), context.create_function(register_gun_shot_effects)?);
        hooks.insert("SetProjectileConfigs".to_string(), context.create_function(set_projectile_configs)?);

        Ok(Self { hooks })
    }
}

impl PreloadPatcher for EmulatedHooks {
    fn patch(&self, ctx: &mlua::prelude::LuaTable) -> Result<(), anyhow::Error> {
        for (name, func) in self.hooks.iter() {
            ctx.set(name.clone(), func)?;
        }

        Ok(())
    }
}

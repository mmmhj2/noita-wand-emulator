//! Execution virtual machine for Noita Lua scripts.

use mlua::Lua;
use std::path::PathBuf;

use crate::lua_vm::{
    injection::{apply_patches_postload, apply_patches_preload},
    tracker::Tracker,
};

mod injection;
pub mod tracker;

pub use injection::{PatcherConfig, EcsEmulationConfig};

pub struct LuaVM {
    vm: Lua,
    tracker: Tracker,
}

/// Extracted from `gun.lua`
const FULL_RESET_SCRIPT: &'static str = r#"reflecting = false
current_action = nil
first_shot   = true
reloading    = false
start_reload = false
got_projectiles = false
state_from_game = nil
discarded           = { }
deck                = { }
hand                = { }
c                   = { }
current_projectile  = nil
current_reload_time =  0
shot_effects        = { }
active_extra_modifiers	= { }
mana = 0.0
state_shuffled         = false
state_cards_drawn      = 0
state_discarded_action = false
state_destroyed_action = false
playing_permanent_card = false
use_game_log = false

gun = {}
ConfigGun_Init( gun )
current_reload_time = gun.reload_time

dont_draw_actions = false
force_stop_draws = false
shot_structure = {}
recursion_limit = 2

root_shot = nil
__globaldata = nil
"#;

impl LuaVM {
    /// Falliable method to create the VM with the default ECS emulation config.
    ///
    /// Parameters
    /// ---
    /// - `path`: Path to the resource root containing `data/`.
    pub fn try_new(path: PathBuf) -> Result<Self, anyhow::Error> {
        Self::try_new_with_ecs_config(path, PatcherConfig::default())
    }

    /// Falliable method to create the VM with an explicit ECS emulation config.
    ///
    /// Parameters
    /// ---
    /// - `path`: Path to the resource root containing `data/`.
    /// - `ecs_config`: Initial HP and money used by the emulated ECS.
    pub fn try_new_with_ecs_config(
        mut path: PathBuf,
        config: PatcherConfig,
    ) -> Result<Self, anyhow::Error> {
        let lua = Lua::new();
        let tracker = Tracker::new();

        apply_patches_preload(&lua, &tracker, &config)?;

        path.push(PathBuf::from("data/scripts/gun/gun.lua"));
        let chunk = lua.load(path);
        chunk.exec()?;

        apply_patches_postload(&lua, &tracker, &config)?;

        Ok(Self { vm: lua, tracker })
    }

    /// Reset all non-constant global states in the Lua virtual machine.
    /// 
    /// Does not touch any Rust side states such as ECS emulators or trackers.
    /// Keeps the action table and global functions unchanged.
    pub fn reset_lua_global_states(&self) {
        self.get_vm()
            .load(FULL_RESET_SCRIPT)
            .exec()
            .expect("full global reset should not fail");
    }

    pub fn get_vm(&self) -> &Lua { &self.vm }
    pub fn get_tracker(&self) -> &Tracker { &self.tracker }
}

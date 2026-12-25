//! Execution virtual machine for Noita Lua scripts.

use std::path::PathBuf;
use mlua::Lua;

use crate::lua_vm::injection::{apply_patches_postload, apply_patches_preload};

mod injection;
mod table;

pub struct LuaVM {
    vm: Lua
}

impl LuaVM {
    /// Falliable method to create the VM.
    /// 
    /// Parameters
    /// ---
    /// - `path`: Path to the data folder containing all related scripts.
    pub fn try_new(mut path: PathBuf) -> Result<Self, anyhow::Error> {
        let lua = Lua::new();

        apply_patches_preload(lua.clone())?;

        path.push(PathBuf::from("data/scripts/gun/gun.lua"));
        let chunk = lua.load(path);
        chunk.exec()?;

        apply_patches_postload(lua.clone())?;

        Ok(Self { vm: lua })
    }

    pub fn get_vm(&self) -> Lua { self.vm.clone() }
}

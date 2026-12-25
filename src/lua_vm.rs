//! Execution virtual machine for Noita Lua scripts.

use std::path::PathBuf;
use mlua::Lua;

use crate::lua_vm::injection::{Patcher, dofile::DofilePatcher};

mod injection;

pub struct LuaVM {
}

impl LuaVM {
    /// Falliable method to create the VM.
    /// 
    /// Parameters
    /// ---
    /// - `path`: Path to the data folder containing all related scripts.
    pub fn try_new(mut path: PathBuf) -> Result<Self, anyhow::Error> {
        let lua = Lua::new();

        let dofile_patcher = DofilePatcher::try_new(lua.clone())?;
        dofile_patcher.patch(&lua.globals())?;

        path.push(PathBuf::from("data/scripts/gun/gun.lua"));
        let chunk = lua.load(path);
        chunk.exec()?;
        Ok(Self {  })
    }
}

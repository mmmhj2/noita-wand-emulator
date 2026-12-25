//! Manages code that should be injected into the lua

use mlua::{Lua, Table};

mod dofile;
mod emulated_hooks;

pub trait Patcher {
    /// Apply patch to the Lua intepreter by mutating the global variable table.
    fn patch(&self, ctx: &Table) -> Result<(), anyhow::Error>;
}

pub fn apply_patches(lua: Lua) -> Result<(), anyhow::Error> {
    let dofile_patcher = dofile::DofilePatcher::try_new(lua.clone())?;
    dofile_patcher.patch(&lua.globals())?;

    let emulated_hooks_patcher = emulated_hooks::EmulatedHooks::try_new(lua.clone())?;
    emulated_hooks_patcher.patch(&lua.globals())?;

    Ok(())
}

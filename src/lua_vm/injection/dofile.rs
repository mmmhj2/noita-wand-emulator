//! Patches global `dofile` and `dofile_once` calls

use std::{cell::{OnceCell, RefCell}, collections::HashSet, marker::PhantomPinned, path::PathBuf, pin::{Pin, pin}, rc::Rc, sync::Arc};
use anyhow::anyhow;
use mlua::{Function, Lua, chunk::Chunk};
use crate::lua_vm::injection::PreloadPatcher;

fn exec(ctx: &Lua, path: &str) -> mlua::Result<()> {
    // TODO: maybe add more guards
    let hijacked_path: PathBuf = [r".", "resources", path].iter().collect();
    let chunk = ctx.load(hijacked_path.as_path());
    chunk.exec()?;
    log::info!("Loaded {} from {}", path, hijacked_path.to_string_lossy());
    Ok(())
}

fn dofile_impl(ctx: &Lua, path: &str) -> mlua::Result<()> {
    log::trace!("Trying to load {} with dofile", path);
    exec(ctx, path)?;
    Ok(())
}

fn dofile_once_impl(ctx: &Lua, path: &str, visited: &mut HashSet<String>) -> mlua::Result<()> {
    log::trace!("Trying to load {} with dofile_once", path);
    if !visited.contains(path) {
        exec(ctx, path)?;
        visited.insert(path.into());
    } else {
        log::trace!("Skipped loading {} due to repetition", path);
    }

    Ok(())
}

pub struct DofilePatcher {
    dofile_func: Function,
    dofile_once_func: Function,
}

impl DofilePatcher {
    pub fn try_new(context: &Lua) -> Result<Self, anyhow::Error> {

        let dofile_func = context.create_function(
            |ctx: &Lua, path: String| dofile_impl(ctx, &path)
        )?;
        let mut visited: HashSet<String> = HashSet::new();
        let dofile_once_func = context.create_function_mut(
            move |ctx: &Lua, path: String| {
                dofile_once_impl(ctx, &path, &mut visited)
            }
        )?;

        Ok(Self { dofile_func, dofile_once_func })
    }
}

impl PreloadPatcher for DofilePatcher {
    fn patch(&self, ctx: &mlua::prelude::LuaTable) -> Result<(), anyhow::Error> {
        ctx.set("dofile", &self.dofile_func)?;
        ctx.set("dofile_once", &self.dofile_once_func)?;

        Ok(())
    }
}

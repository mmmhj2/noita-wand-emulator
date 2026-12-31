//! Patches global `dofile` and `dofile_once` calls

use std::{
    cell::{OnceCell, RefCell},
    collections::HashSet,
    path::PathBuf,
    rc::Rc,
};

use crate::lua_vm::injection::PreloadPatcher;
use mlua::{Function, Lua};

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

fn dofile_once_impl(
    ctx: &Lua,
    path: &str,
    visited: &Rc<RefCell<HashSet<String>>>,
) -> mlua::Result<()> {
    log::trace!("Trying to load {} with dofile_once", path);
    if !visited.borrow().contains(path) {
        exec(ctx, path)?;
        visited.borrow_mut().insert(path.into());
    } else {
        log::trace!("Skipped loading {} due to repetition", path);
    }

    Ok(())
}

/// Shared state of the `dofile_once` emulation.
///
/// A fresh VM starts with an empty set, which is populated while `gun.lua` is
/// loaded. Reusing a VM must restore that post-initialization set, rather than
/// merely emptying it.
#[derive(Clone)]
pub struct DofileOnceState {
    visited: Rc<RefCell<HashSet<String>>>,
    baseline: OnceCell<HashSet<String>>,
}

impl DofileOnceState {
    pub fn baseline_snapshot(&self) {
        self.baseline
            .set(self.visited.borrow().clone())
            .expect("baseline snapshot should only be saved once per state")
    }

    pub fn restore(&self) {
        *self.visited.borrow_mut() = self
            .baseline
            .get()
            .expect("baseline snapshot should be saved before restoring")
            .clone();
    }
}

pub struct DofilePatcher {
    dofile_func: Function,
    dofile_once_func: Function,
    state: DofileOnceState,
}

impl DofilePatcher {
    pub fn try_new(context: &Lua) -> Result<Self, anyhow::Error> {
        let dofile_func =
            context.create_function(|ctx: &Lua, path: String| dofile_impl(ctx, &path))?;
        let visited = Rc::new(RefCell::new(HashSet::new()));
        let visited_for_func = visited.clone();
        let dofile_once_func = context.create_function(move |ctx: &Lua, path: String| {
            dofile_once_impl(ctx, &path, &visited_for_func)
        })?;

        Ok(Self {
            dofile_func,
            dofile_once_func,
            state: DofileOnceState {
                visited,
                baseline: OnceCell::new(),
            },
        })
    }

    pub fn state(&self) -> DofileOnceState {
        self.state.clone()
    }
}

impl PreloadPatcher for DofilePatcher {
    fn patch(&self, ctx: &mlua::prelude::LuaTable) -> Result<(), anyhow::Error> {
        ctx.set("dofile", &self.dofile_func)?;
        ctx.set("dofile_once", &self.dofile_once_func)?;

        Ok(())
    }
}

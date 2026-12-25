//! Patches global `dofile` and `dofile_once` calls

use std::{cell::{OnceCell, RefCell}, collections::HashSet, marker::PhantomPinned, path::PathBuf, pin::{Pin, pin}, rc::Rc, sync::Arc};
use anyhow::anyhow;
use mlua::{Function, Lua, chunk::Chunk};
use crate::lua_vm::injection::PreloadPatcher;

struct DofilePatcherImpl {
    pub context: Lua,
    // TODO: check multithreading problem
    pub visited: RefCell<HashSet<String>>
}

impl DofilePatcherImpl {
    fn new(context: Lua) -> Self {
        DofilePatcherImpl {
            context,
            visited: RefCell::new(HashSet::new())
        }
    }

    fn exec(&self, path: &str) -> mlua::Result<()> {
        // TODO: maybe add more guards
        let hijacked_path: PathBuf = [r".", "resources", path].iter().collect();
        let chunk = self.context.load(hijacked_path.as_path());
        chunk.exec()?;
        log::info!("Loaded {} from {}", path, hijacked_path.to_string_lossy());
        Ok(())
    }

    fn dofile_impl(&self, path: &str) -> mlua::Result<()> {
        log::trace!("Trying to load {} with dofile", path);
        self.exec(path)?;
        Ok(())
    }
    fn dofile_once_impl(&self, path: &str) -> mlua::Result<()> {
        log::trace!("Trying to load {} with dofile_once", path);
        if !self.visited.borrow().contains(path) {
            self.exec(path)?;
            self.visited.borrow_mut().insert(path.into());
        } else {
            log::trace!("Skipped loading {} due to repetition", path);
        }

        Ok(())
    }
}

pub struct DofilePatcher {
    inner: Rc<DofilePatcherImpl>,
    dofile_func: OnceCell<Function>,
    dofile_once_func: OnceCell<Function>,
}

impl DofilePatcher {
    pub fn try_new(context: Lua) -> Result<Self, anyhow::Error> {

        let ret = Self {
            inner: Rc::new(DofilePatcherImpl::new(context)),
            dofile_func: OnceCell::new(),
            dofile_once_func: OnceCell::new()
        };

        let inner = ret.inner.clone();
        let dofile_func = ret.inner.context.create_function(move |_, path: String| inner.dofile_impl(&path))?;
        let inner = ret.inner.clone();
        let dofile_once_func = ret.inner.context.create_function( move |_, path: String| inner.dofile_once_impl(&path))?;
        ret.dofile_func.set(dofile_func).expect("hooks should not be initialized");
        ret.dofile_once_func.set(dofile_once_func).expect("hooks should not be initialized");
        Ok(ret)
    }
}

impl PreloadPatcher for DofilePatcher {
    fn patch(&self, ctx: &mlua::prelude::LuaTable) -> Result<(), anyhow::Error> {
        ctx.set("dofile", self.dofile_func.get().expect("patcher should be initialized"))?;
        ctx.set("dofile_once", self.dofile_once_func.get().expect("patcher should be initialized"))?;

        Ok(())
    }
}

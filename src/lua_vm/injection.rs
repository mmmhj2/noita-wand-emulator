//! Manages code that should be injected into the lua

use mlua::{Function, Lua, Table};

use crate::lua_vm::tracker::Tracker;

mod deck_action_trampoline;
mod deck_util_trampoline;
mod dofile;
mod emulated_ecs_hooks;
mod emulated_hooks;
mod engine_function_trampoline;
mod random;
mod recursion_check_trampoline;

pub use dofile::DofileOnceState;
pub use emulated_ecs_hooks::EcsEmulationConfig;

#[derive(Debug, Default)]
pub struct PatcherConfig {
    pub ecs: EcsEmulationConfig,
}

pub trait PreloadPatcher {
    /// Apply patch to the Lua intepreter by mutating the global variable table.
    fn patch(&self, ctx: &Table) -> Result<(), anyhow::Error>;
}

pub trait PostloadPatcher {
    fn patch(&self, lua: &Lua) -> Result<(), anyhow::Error>;
}

/// Rust-side state installed by the pre-load patches that must be reset
/// between shots.
pub struct PreloadState {
    pub dofile_once: DofileOnceState,
}

pub fn apply_patches_preload(
    lua: &Lua,
    tracker: &Tracker,
    config: &PatcherConfig,
) -> Result<PreloadState, anyhow::Error> {
    let dofile_patcher = dofile::DofilePatcher::try_new(lua)?;
    dofile_patcher.patch(&lua.globals())?;
    let dofile_once = dofile_patcher.state();

    let emulated_hooks_patcher = emulated_hooks::EmulatedCallbackHooks::try_new(lua, tracker)?;
    emulated_hooks_patcher.patch(&lua.globals())?;

    let emulated_ecs_hooks_patcher =
        emulated_ecs_hooks::EmulatedEcsHooks::try_new(lua, &config.ecs)?;
    emulated_ecs_hooks_patcher.patch(&lua.globals())?;

    let random_patcher = random::PrngPatcher::try_new(lua, &Default::default())?;
    random_patcher.patch(&lua.globals())?;

    Ok(PreloadState { dofile_once })
}

pub fn apply_patches_postload(
    lua: &Lua,
    tracker: &Tracker,
    _config: &PatcherConfig,
) -> Result<(), anyhow::Error> {
    let deck_action_trampoline_patcher = deck_action_trampoline::DeckActionTrampoline::new(tracker);
    deck_action_trampoline_patcher.patch(lua)?;

    let engine_function_trampoline_patcher =
        engine_function_trampoline::EngineFunctionTrampoline::new(tracker);
    engine_function_trampoline_patcher.patch(lua)?;

    #[cfg(not(feature = "thin"))]
    {
        let deck_trampoline_patcher = deck_util_trampoline::DeckUtilTrampoline::new(tracker);
        deck_trampoline_patcher.patch(lua)?;

        let recursion_check_trampoline_patcher =
            recursion_check_trampoline::RecursionCheckTrampoline::new(tracker);
        recursion_check_trampoline_patcher.patch(lua)?;
    }

    Ok(())
}

pub trait TrampolinePatcher {
    /// Generate the trampolined name from the orignal name.
    fn trampolined_name(orig: &str) -> String;

    fn generate_trampoline<F, A, R>(lua: &Lua, name: &str, interceptor: F) -> mlua::Result<()>
    where
        F: Fn(&Lua, A) -> mlua::Result<R> + mlua::MaybeSend + 'static,
        A: mlua::FromLuaMulti,
        R: mlua::IntoLuaMulti,
    {
        let new_func = lua.create_function(interceptor)?;
        Self::set_trampoline(lua, name, new_func)
    }

    fn set_trampoline(lua: &Lua, name: &str, trampolined: Function) -> mlua::Result<()> {
        let globals = lua.globals();
        let old_func = globals.get::<mlua::Function>(name)?;
        globals.set(Self::trampolined_name(name), old_func)?;
        globals.set(name, trampolined)
    }
}

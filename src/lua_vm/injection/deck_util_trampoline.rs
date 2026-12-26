//! Bounce methods for tracing deck manupulation via Lua deck utility functions.

use mlua::{Function, Lua, MultiValue};

use crate::lua_vm::injection::{PostloadPatcher};

pub struct DeckUtilTrampoline;

impl DeckUtilTrampoline {
    pub fn new() -> Self { Self }

    fn trampolined_name(name: &str) -> String {
        let mut s = name.to_string();
        s.push_str("_original_dut");
        s
    }

    fn generate_trampoline<F, A, R>(lua: &Lua, name: &str, interceptor: F) -> mlua::Result<()>
    where
        F: Fn(&Lua, A) -> mlua::Result<R> + mlua::MaybeSend + 'static,
        A: mlua::FromLuaMulti,
        R: mlua::IntoLuaMulti,
    {
        let globals = lua.globals();
        let old_func = globals.get::<Function>(name)?;
        let new_func = lua.create_function(interceptor)?;
        globals.set(Self::trampolined_name(name), old_func)?;
        globals.set(name, new_func)
    }

    fn order_deck(lua: &Lua, _: ()) -> mlua::Result<()> {
        log::info!("called order_deck");
        lua.globals()
            .get::<Function>(Self::trampolined_name("order_deck"))?
            .call::<()>(())
    }

    fn play_action(lua: &Lua, args: MultiValue) -> mlua::Result<()> {
        // action id is intercepted by `OnActionPlayed` hook.
        log::info!("called play_action");
        lua.globals()
            .get::<Function>(Self::trampolined_name("play_action"))?
            .call::<()>(args)
    }

    fn draw_action(lua: &Lua, instant_reload_if_empty: bool) -> mlua::Result<()> {
        log::info!("called draw_action (instant_reload_if_empty={})", instant_reload_if_empty);
        lua.globals()
            .get::<Function>(Self::trampolined_name("draw_action"))?
            .call::<()>(instant_reload_if_empty)
    }

    fn draw_actions(lua: &Lua, (how_many, instant_reload_if_empty): (i64, bool)) -> mlua::Result<()> {
        log::info!("called draw_actions (how_many={}, instant_reload_if_empty={})", how_many, instant_reload_if_empty);
        lua.globals()
            .get::<Function>(Self::trampolined_name("draw_actions"))?
            .call::<()>((how_many, instant_reload_if_empty))
    }
}

impl PostloadPatcher for DeckUtilTrampoline {
    fn patch(&self, lua: &mlua::prelude::Lua) -> Result<(), anyhow::Error> {
        Self::generate_trampoline(lua, "order_deck"  , Self::order_deck)?;
        Self::generate_trampoline(lua, "play_action" , Self::play_action)?;
        Self::generate_trampoline(lua, "draw_action" , Self::draw_action)?;
        Self::generate_trampoline(lua, "draw_actions", Self::draw_actions)?;
        
        Ok(())
    }
}

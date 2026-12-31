//! Bounce methods for tracing deck manupulation via Lua deck utility functions.

use mlua::{Function, Lua, MultiValue};

use crate::lua_vm::injection::{PostloadPatcher, TrampolinePatcher};

pub struct DeckUtilTrampoline;

impl TrampolinePatcher for DeckUtilTrampoline {
    fn trampolined_name(orig: &str) -> String {
        let mut s = orig.to_string();
        s.push_str("_original_dut");
        s
    }
}

impl DeckUtilTrampoline {
    pub fn new() -> Self {
        Self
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

    fn draw_action(lua: &Lua, instant_reload_if_empty: bool) -> mlua::Result<bool> {
        let mana = lua
            .globals()
            .get::<f64>("mana")
            .expect("mana should present");

        log::info!(
            "called draw_action (instant_reload_if_empty={})",
            instant_reload_if_empty
        );
        let ret = lua
            .globals()
            .get::<Function>(Self::trampolined_name("draw_action"))?
            .call(instant_reload_if_empty)?;

        let new_mana = lua
            .globals()
            .get::<f64>("mana")
            .expect("mana should present");

        log::info!(
            "draw_action {} (mana: {} -> {})",
            if ret { "succeeded" } else { "failed" },
            mana,
            new_mana
        );
        Ok(ret)
    }

    fn draw_actions(
        lua: &Lua,
        (how_many, instant_reload_if_empty): (i64, bool),
    ) -> mlua::Result<()> {
        let dont_draw_actions = lua
            .globals()
            .get::<bool>("dont_draw_actions")
            .expect("dont_draw_actions should exist");

        log::info!(
            "called draw_actions (how_many={}, instant_reload_if_empty={}), dont_draw_actions={}",
            how_many,
            instant_reload_if_empty,
            dont_draw_actions
        );

        lua.globals()
            .get::<Function>(Self::trampolined_name("draw_actions"))?
            .call::<()>((how_many, instant_reload_if_empty))
    }
}

impl PostloadPatcher for DeckUtilTrampoline {
    fn patch(&self, lua: &mlua::prelude::Lua) -> Result<(), anyhow::Error> {
        Self::generate_trampoline(lua, "order_deck", Self::order_deck)?;
        Self::generate_trampoline(lua, "play_action", Self::play_action)?;
        Self::generate_trampoline(lua, "draw_action", Self::draw_action)?;
        Self::generate_trampoline(lua, "draw_actions", Self::draw_actions)?;

        Ok(())
    }
}

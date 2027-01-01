//! Bounce methods for tracing deck manupulation via Lua deck utility functions.

use mlua::{Function, Lua, MultiValue};

use crate::lua_vm::{injection::{PostloadPatcher, TrampolinePatcher}, tracker::Tracker};

pub struct DeckUtilTrampoline {
    tracker: Tracker
}

impl TrampolinePatcher for DeckUtilTrampoline {
    fn trampolined_name(orig: &str) -> String {
        let mut s = orig.to_string();
        s.push_str("_original_dut");
        s
    }
}

impl DeckUtilTrampoline {
    pub fn new(tracker: &Tracker) -> Self {
        Self {
            tracker: tracker.clone()
        }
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
        tracker: &Tracker,
        lua: &Lua,
        (how_many, instant_reload_if_empty): (i64, bool),
    ) -> mlua::Result<()> {
        let dont_draw_actions = lua
            .globals()
            .get::<bool>("dont_draw_actions")
            .expect("dont_draw_actions should exist");

        if dont_draw_actions {
            tracker.get_draw_statistics_tracker().draw_failed(how_many as usize);
        } else {
            tracker.get_draw_statistics_tracker().draw_succeeded(how_many as usize);
        }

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

        let tracker_moved = self.tracker.clone();
        let draw_actions = lua.create_function(
            move |lua: &Lua, (how_many, instant_reload_if_empty): (i64, bool)| {
                Self::draw_actions(&tracker_moved, lua, (how_many, instant_reload_if_empty))
            }
        )?;
        Self::set_trampoline(lua, "draw_actions", draw_actions)?;

        Ok(())
    }
}

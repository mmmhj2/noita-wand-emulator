//! Trampoline for engine functions beginning with underscore (e.g. `_start_shot`)

use mlua::{Function, Lua};

use crate::{
    lua_vm::{
        injection::{PostloadPatcher, TrampolinePatcher},
        tracker::Tracker,
    },
    utils::call_graph::stack_frames::{
        ProjectileStackFrame::ProjectileStateGroup, ProjectileStateGroupStackFrame::Initial,
    },
};

pub struct EngineFunctionTrampoline {
    tracker: Tracker,
}

impl EngineFunctionTrampoline {
    pub fn new(tracker: &Tracker) -> Self {
        Self {
            tracker: tracker.clone(),
        }
    }

    fn draw_actions_for_shot(
        tracker: &Tracker,
        lua: &Lua,
        can_reload_at_end: bool,
    ) -> mlua::Result<()> {
        let _guard = tracker
            .get_projectile_stack_tracker()
            .push(ProjectileStateGroup(Initial));

        let old_func = lua
            .globals()
            .get::<Function>(Self::trampolined_name("_draw_actions_for_shot"))?;
        let ret = old_func.call::<()>(can_reload_at_end)?;

        Ok(())
    }
}

impl TrampolinePatcher for EngineFunctionTrampoline {
    fn trampolined_name(orig: &str) -> String {
        let mut s = orig.to_string();
        s.push_str("_original_eft");
        s
    }
}

impl PostloadPatcher for EngineFunctionTrampoline {
    fn patch(&self, lua: &mlua::prelude::Lua) -> Result<(), anyhow::Error> {
        let tracker_moved = self.tracker.clone();
        Self::generate_trampoline(
            lua,
            "_draw_actions_for_shot",
            move |lua: &Lua, can_reload_at_end: bool| {
                Self::draw_actions_for_shot(&tracker_moved, lua, can_reload_at_end)
            },
        )?;
        Ok(())
    }
}

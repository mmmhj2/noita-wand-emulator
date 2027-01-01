//! Trampoline for recursion check (`check_recursion()`)

use mlua::{Lua, Table};

use crate::{
    lua_vm::{injection::{PostloadPatcher, TrampolinePatcher}, tracker::{self, Tracker}}, utils::table::utils::NilToString,
};

pub struct RecursionCheckTrampoline {
    tracker: Tracker
}

impl RecursionCheckTrampoline {
    pub fn new(tracker: &Tracker) -> Self {
        Self {
            tracker: tracker.clone()
        }
    }

    fn check_recursion(
        tracker: &Tracker,
        lua: &Lua,
        (data, rec): (Option<Table>, Option<i64>)
    ) -> mlua::Result<i64> {
        let (id, iid) = match data.as_ref() {
            Some(data) => (
                data.get::<String>("id")?,
                data.get::<Option<i64>>("inventoryitem_id")?
                    .unwrap_to_string(),
            ),
            None => ("<nil>".to_string(), "<nil>".to_string()),
        };

        use mlua::Function;
        let old_func = lua
            .globals()
            .get::<Function>(Self::trampolined_name("check_recursion"))?;
        let ret = old_func.call::<i64>((data, rec))?;

        if ret < 0 {
            tracker.get_draw_statistics_tracker().reccheck(true);
            log::info!(
                "Trace: recursion check for {} (iid={}, rec={}) failed.",
                id,
                iid,
                rec.unwrap_or(0)
            );
        } else {
            tracker.get_draw_statistics_tracker().reccheck(false);
            log::info!(
                "Trace: recursion check for {} (iid={}, rec={}) succeeded.",
                id,
                iid,
                rec.unwrap_or(0)
            );
        }
        Ok(ret)
    }
}

impl TrampolinePatcher for RecursionCheckTrampoline {
    fn trampolined_name(orig: &str) -> String {
        let mut s = orig.to_string();
        s.push_str("_original_rct");
        s
    }
}

impl PostloadPatcher for RecursionCheckTrampoline {
    fn patch(&self, lua: &mlua::prelude::Lua) -> Result<(), anyhow::Error> {
        let tracker_moved = self.tracker.clone();
        let check_recursion = lua.create_function(
            move |lua: &Lua, (data, rec): (Option<Table>, Option<i64>)| {
                Self::check_recursion(&tracker_moved, lua, (data, rec))
            }
        )?;
        Self::set_trampoline(lua, "check_recursion", check_recursion)?;
        Ok(())
    }
}

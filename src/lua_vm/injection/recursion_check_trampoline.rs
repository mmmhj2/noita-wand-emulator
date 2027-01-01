//! Trampoline for recursion check (`check_recursion()`)

use mlua::{Lua, Table};

use crate::{
    lua_vm::injection::{PostloadPatcher, TrampolinePatcher},
    utils::table::utils::NilToString,
};

pub struct RecursionCheckTrampoline;

impl RecursionCheckTrampoline {
    pub fn new() -> Self {
        Self
    }

    fn check_recursion(lua: &Lua, (data, rec): (Option<Table>, Option<i64>)) -> mlua::Result<i64> {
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
            log::info!(
                "Trace: recursion check for {} (iid={}, rec={}) failed.",
                id,
                iid,
                rec.unwrap_or(0)
            );
        } else {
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
        Self::generate_trampoline(lua, "check_recursion", Self::check_recursion)?;
        Ok(())
    }
}

//! Trampoline injected for all actions.
//! 
//! Lua 5.1 does not support patching `table.insert()` etc. as they don't respect
//! metatable methods. We patch `action` calls instead to record decks.

use mlua::{Function, Lua, MultiValue, Table};

use crate::lua_vm::injection::PostloadPatcher;

pub struct DeckActionTrampoline;

const WATCHED_TABLE_NAMES: [&'static str; 3] = [
    "deck",
    "hand",
    "discard"
];

impl DeckActionTrampoline {
    pub fn new() -> Self { Self }

    fn patched_action(
        id: &str,
        old_action: &Function,
        lua: &Lua,
        recursion_level: Option<i64>,
        iteration: Option<i64>
    ) -> mlua::Result<()> {
        log::info!(
            "Trace: action for {} invoked (recursion_level={}, iteration={}).",
            id,
            recursion_level.map_or("<nil>".to_string(), |x| x.to_string()),
            iteration.map_or("<nil>".to_string(), |x| x.to_string()),
        );
        old_action.call::<()>((recursion_level, iteration))
    }
}

impl PostloadPatcher for DeckActionTrampoline {
    fn patch(&self, lua: &Lua) -> Result<(), anyhow::Error> {
        let actions = lua.globals().get::<Table>("actions")?;

        for item in actions.sequence_values::<Table>() {
            let action = item?;
            let id = action.get::<String>("id")?;
            log::trace!("Injecting trampoline for action {}", id);

            let old_action = action.get::<Function>("action")?;
            let new_action = lua.create_function(
                move |lua: &Lua, (recursion_level, iteration): (Option<i64>, Option<i64>)| {
                    Self::patched_action(
                        &id,
                        &old_action,
                        lua,
                        recursion_level,
                        iteration
                    )
            })?;
            action.set("action", new_action)?;
        }

        Ok(())
    }
}

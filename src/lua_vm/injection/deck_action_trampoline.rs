//! Trampoline injected for all actions.
//!
//! Lua 5.1 does not support patching `table.insert()` etc. as they don't respect
//! metatable methods. We patch `action` calls instead to record decks.

use mlua::{Function, Lua, Table};

use crate::{
    lua_vm::{injection::PostloadPatcher, tracker::Tracker},
    utils::{call_graph::stack_frames::ActionStackFrame, table::utils::NilToString},
};

pub struct DeckActionTrampoline {
    tracker: Tracker,
}

impl DeckActionTrampoline {
    pub fn new(tracker: &Tracker) -> Self {
        Self {
            tracker: tracker.clone(),
        }
    }

    fn patched_action(
        tracker: &Tracker,
        id: &str,
        old_action: &Function,
        lua: &Lua,
        recursion_level: Option<i64>,
        iteration: Option<i64>,
    ) -> mlua::Result<Option<i64>> {
        log::info!(
            "Trace: action for {} invoked (recursion_level={}, iteration={}).",
            id,
            recursion_level.unwrap_to_string(),
            iteration.unwrap_to_string(),
        );

        let dont_draw_actions = lua.globals()
            .get::<bool>("dont_draw_actions")?;

        let _guard = tracker.get_action_stack_tracker().push(ActionStackFrame {
            id: id.to_string(),
            recursion_level,
            iteration,
            dont_draw_actions
        });

        let result: Option<i64> = old_action.call((recursion_level, iteration))?;

        Ok(result)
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
            let tracker = self.tracker.clone();
            let new_action = lua.create_function(
                move |lua: &Lua, (recursion_level, iteration): (Option<i64>, Option<i64>)| {
                    Self::patched_action(
                        &tracker,
                        &id,
                        &old_action,
                        lua,
                        recursion_level,
                        iteration,
                    )
                },
            )?;
            action.set("action", new_action)?;
        }

        Ok(())
    }
}
